//! Automatización: reglas «si pasa X, haz Y» (cae un equipo, un disco se llena → incidencia o tarea) y webhooks de
//! entrada para que otras herramientas (Veeam, Synology…) abran incidencias o dejen eventos en catlan.
use super::{Ctx, Perm, Route, err, js, no_content, r};
use crate::crypto::{ct_eq, sha256_hex, token_urlsafe};
use crate::db::{q, val};
use crate::monitor;
use crate::p;
use crate::server::Resp;
use crate::util::{J, bad, py_str, trunc};
use crate::validate::INC_PRIO;
use anyhow::Result;
use serde_json::{Value, json};

pub fn routes() -> Vec<Route> {
    vec![
        r("GET", "/api/rules", Perm::User, |_| Ok(js(200, q(RULES, p![])?.rows))),
        r("POST", "/api/rules", Perm::Admin, Ctx::rule_save),
        r("PUT", "/api/rules/{id}", Perm::Admin, Ctx::rule_save),
        r("DELETE", "/api/rules/{id}", Perm::Admin, Ctx::rule_delete),
        r("GET", "/api/hooks", Perm::Admin, |_| hooks_view()),
        r("POST", "/api/hooks", Perm::Admin, Ctx::hook_token),
        // la herramienta de fuera se identifica con el token de la URL
        r("POST", "/api/hook/{token}", Perm::Free, Ctx::hook_in),
    ]
}

const RULES: &str = "SELECT r.*, i.name AS item_name, u.name AS assignee_name, g.name AS grp_name FROM rules r LEFT JOIN items i ON i.id = r.item \
                     LEFT JOIN users u ON u.id = r.assignee LEFT JOIN groups g ON g.id = r.grp ORDER BY r.name COLLATE NOCASE";
pub const EVENTS: &[&str] = &["down", "disk"];
const ACTIONS: &[&str] = &["incident", "task"];

/// Abre una incidencia si no hay ya una abierta con el mismo título (una regla que salta cada minuto no abre sesenta).
/// Devuelve su id si la ha abierto.
pub fn open_incident(title: &str, body: &str, prio: &str, assignee: Option<i64>, grp: Option<i64>, item: Option<i64>, who: &str) -> Result<Option<i64>> {
    if !q("SELECT 1 FROM incidents WHERE title=? AND status NOT IN ('resuelta', 'cerrada')", p![title])?.is_empty() {
        return Ok(None);
    }
    let id = q("INSERT INTO incidents(title, body, priority, assignee, grp, item) VALUES(?,?,?,?,?,?)", p![title, body, prio, assignee, grp, item])?.lastrowid;
    q("INSERT INTO notes(incident, who, text, change) VALUES(?, ?, 'abrió la incidencia', 1)", p![id, who])?;
    q("INSERT INTO log(who, action, kind, ref, name, data) VALUES(?, 'crear', 'incident', ?, ?, ?)", p![who, id, title, json!({"title": title, "priority": prio, "item": item}).to_string()])?;
    if prio == "crítica" {
        monitor::notify(&format!("catlan: incidencia crítica INC-{id}: {title}"), &format!("Abierta por {who}.\n\n{body}\n\n-- catlan"));
    }
    Ok(Some(id))
}

/// Pasa algo (`event`) en un equipo: las reglas activas que encajan hacen lo suyo. `value`: el % del disco.
/// El título no lleva el valor: así se reconoce la misma incidencia o tarea mientras siga abierta.
pub fn fire(event: &str, item: Option<i64>, value: f64, what: &str, detail: &str) -> Result<()> {
    for r in q("SELECT * FROM rules WHERE active=1 AND event=? AND (item IS NULL OR item=?)", p![event, item])? {
        if event == "disk" && value < r.f("threshold").unwrap_or(90.0) {
            continue;
        }
        let who = format!("regla · {}", r.s("name"));
        let title = trunc(what, 200);
        if r.s("action") == "task" {
            let Some(user) = r.i("assignee") else { continue };
            if q("SELECT 1 FROM tasks WHERE user=? AND text=? AND col != 'hecho'", p![user, &title])?.is_empty() {
                q("INSERT INTO tasks(user, text, col, pos) VALUES(?, ?, 'pendiente', -1)", p![user, &title])?;
                q("INSERT INTO log(who, action, kind, ref, name, data) VALUES(?, 'crear', 'task', ?, ?, ?)", p![&who, user, &title, json!({"detalle": detail}).to_string()])?;
            }
        } else {
            open_incident(&title, &format!("{detail}\n\nAbierta automáticamente por la regla «{}».", r.s("name")), r.s("priority"), r.i("assignee"), r.i("grp"), item, &who)?;
        }
    }
    Ok(())
}

/// Una regla que falla no para al monitor: se apunta y sigue.
pub fn fire_quiet(event: &str, item: Option<i64>, value: f64, what: &str, detail: &str) {
    if let Err(e) = fire(event, item, value, what, detail) {
        eprintln!("regla ({event}): {e:#}");
    }
}

fn hooks_view() -> Result<Resp> {
    let set = val("SELECT v FROM meta WHERE k='hook_token'", p![])?.is_string();
    let recent = q("SELECT ts, who, action, ref, name, data FROM log WHERE kind='hook' ORDER BY id DESC LIMIT 30", p![])?.rows;
    Ok(js(200, json!({"set": set, "recent": recent})))
}

/// Palabras que dicen cómo ha ido, en lo que manda la herramienta (Veeam, Synology, scripts…).
pub fn verdict(status: &str, text: &str) -> &'static str {
    let s = format!("{status} {text}").to_lowercase();
    let has = |ws: &[&str]| ws.iter().any(|w| s.contains(w));
    if has(&["fail", "error", "fallo", "fallid", "critical", "crític", "abort"]) {
        "fallo"
    } else if has(&["warn", "aviso", "advertencia"]) {
        "aviso"
    } else {
        "ok"
    }
}

impl Ctx {
    fn rule_save(&mut self) -> Result<Resp> {
        let b = self.body()?;
        let txt = |k: &str| b.get(k).and_then(Value::as_str).unwrap_or("").trim().to_string();
        let opt = |k: &str| b.get(k).and_then(Value::as_i64);
        let (name, event, action, prio) = (trunc(&txt("name"), 120), txt("event"), txt("action"), txt("priority"));
        if name.is_empty() {
            return bad("ponle un nombre a la regla");
        }
        if !EVENTS.contains(&event.as_str()) || !ACTIONS.contains(&action.as_str()) {
            return bad("event: down o disk; action: incident o task");
        }
        let prio = if prio.is_empty() { "alta".to_string() } else { prio };
        if !INC_PRIO.contains(&prio.as_str()) {
            return bad("prioridad no válida");
        }
        if action == "task" && opt("assignee").is_none() {
            return bad("una tarea va al tablero de alguien: elige a quién");
        }
        let threshold = b.get("threshold").and_then(Value::as_f64).unwrap_or(90.0);
        if !(1.0..=100.0).contains(&threshold) {
            return bad("el umbral va de 1 a 100 %");
        }
        let active = b.get("active").and_then(Value::as_bool).unwrap_or(true);
        let args = p![&name, &event, opt("item"), threshold, &action, &prio, opt("assignee"), opt("grp"), active];
        let id = if self.req.method == "POST" {
            q("INSERT INTO rules(name, event, item, threshold, action, priority, assignee, grp, active) VALUES(?,?,?,?,?,?,?,?,?)", args)?.lastrowid
        } else {
            let mut args = args;
            args.push(crate::db::IntoSql::sql(self.id()));
            if q("UPDATE rules SET name=?, event=?, item=?, threshold=?, action=?, priority=?, assignee=?, grp=?, active=?, updated=CURRENT_TIMESTAMP WHERE id=?", args)?.rowcount == 0 {
                return Ok(err(404, "no existe"));
            }
            self.id()
        };
        self.log(if self.req.method == "POST" { "crear" } else { "editar" }, "rule", id, &name, &b)?;
        Ok(js(200, json!({"id": id})))
    }

    fn rule_delete(&mut self) -> Result<Resp> {
        let name = val("SELECT name FROM rules WHERE id=?", p![self.id()])?;
        if q("DELETE FROM rules WHERE id=?", p![self.id()])?.rowcount == 0 {
            return Ok(err(404, "no existe"));
        }
        self.log("borrar", "rule", self.id(), &name, &json!({}))?;
        Ok(no_content())
    }

    /// Una URL nueva para los webhooks: se enseña una vez (se guarda solo su sha256). La anterior deja de valer.
    fn hook_token(&mut self) -> Result<Resp> {
        let t = token_urlsafe(24);
        q("INSERT OR REPLACE INTO meta(k, v) VALUES('hook_token', ?)", p![sha256_hex(&t)])?;
        self.log("editar", "hook", 0, "URL de los webhooks de entrada", &json!({}))?;
        Ok(js(200, json!({"token": t})))
    }

    /// Lo que manda otra herramienta. JSON con title/subject, text/message/body, status (ok, warning, error…), source,
    /// priority, item (id) o host (IP o nombre del equipo) e incident (true: abrir incidencia aunque vaya bien).
    /// Si va mal, incidencia; si no, un evento en Actividad.
    fn hook_in(&mut self) -> Result<Resp> {
        let ip = self.req.ip.clone();
        if super::throttled(&ip) {
            return Ok(err(429, "demasiados intentos"));
        }
        let saved = val("SELECT v FROM meta WHERE k='hook_token'", p![])?;
        let given = sha256_hex(self.param("token").unwrap_or(""));
        if !saved.as_str().is_some_and(|s| ct_eq(s.as_bytes(), given.as_bytes())) {
            super::failed(&ip);
            return Ok(err(403, "token no válido"));
        }
        let b: Value = serde_json::from_slice(&self.req.body).unwrap_or_else(|_| json!({"text": String::from_utf8_lossy(&self.req.body)}));
        let pick = |ks: &[&str], n: usize| ks.iter().find_map(|k| b.get(*k).filter(|v| !v.is_null()).map(|v| trunc(py_str(v).trim(), n))).unwrap_or_default();
        let text = pick(&["text", "message", "body", "description", "msg"], 4000);
        let source =
            [pick(&["source", "app", "from"], 60), self.qs.get("source").map(|v| trunc(&v[0], 60)).unwrap_or_default()].into_iter().find(|s| !s.is_empty()).unwrap_or_else(|| "webhook".into());
        let mut title = pick(&["title", "subject", "name", "event", "job"], 200);
        if title.is_empty() {
            title = trunc(text.lines().next().unwrap_or(""), 200);
        }
        if title.is_empty() {
            return bad("manda al menos title o text");
        }
        let status = pick(&["status", "result", "state", "level", "severity"], 40);
        let v = verdict(&status, &format!("{title} {text}"));
        let host = pick(&["host", "hostname", "ip", "device"], 200);
        let item = match b.get("item").and_then(Value::as_i64) {
            Some(i) => Some(i),
            None if !host.is_empty() => q("SELECT id FROM items WHERE ip=? OR name=? COLLATE NOCASE LIMIT 1", p![&host, &host])?.one().and_then(|r| r.i("id")),
            None => None,
        };
        let backup = format!("{source} {title} {text}").to_lowercase();
        let backup = ["backup", "copia", "veeam", "hyper backup", "replica", "réplica"].iter().any(|w| backup.contains(w));
        let who = format!("webhook · {source}");
        let mut inc = None;
        if v != "ok" || b.get("incident").and_then(Value::as_bool) == Some(true) {
            let prio = b.get("priority").and_then(Value::as_str).filter(|p| INC_PRIO.contains(p)).unwrap_or(if v == "fallo" { "alta" } else { "media" });
            inc = open_incident(&format!("{source}: {title}"), &text, prio, None, None, item, &who)?;
        }
        q(
            "INSERT INTO log(who, action, kind, ref, name, data) VALUES(?, ?, 'hook', ?, ?, ?)",
            p![&who, v, inc.unwrap_or(0), &title, json!({"source": source, "status": status, "text": trunc(&text, 500), "item": item, "backup": backup}).to_string()],
        )?;
        Ok(js(201, json!({"ok": true, "result": v, "incident": inc})))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn veredicto_de_lo_que_llega() {
        assert_eq!(verdict("", "Backup job Diario finished with Failed"), "fallo");
        assert_eq!(verdict("Warning", "Job Diario"), "aviso");
        assert_eq!(verdict("Success", "Hyper Backup: la tarea ha terminado"), "ok");
    }

    #[test]
    fn una_regla_no_repite_incidencia() {
        crate::db::test_init();
        q("INSERT INTO rules(name, event, action, priority) VALUES('caídas', 'down', 'incident', 'alta')", p![]).unwrap();
        q("INSERT INTO rules(name, event, action, threshold, assignee) VALUES('discos', 'disk', 'task', 90, 1)", p![]).unwrap();
        for _ in 0..3 {
            fire("down", None, 0.0, "Cae el switch de prueba", "no responde").unwrap();
            fire("disk", None, 95.0, "Disco C: casi lleno en PC-prueba", "95 %").unwrap();
            fire("disk", None, 50.0, "Disco D: en PC-prueba", "50 %").unwrap();
        }
        assert_eq!(val("SELECT count(*) FROM incidents WHERE title='Cae el switch de prueba'", p![]).unwrap(), 1);
        assert_eq!(val("SELECT count(*) FROM tasks WHERE text='Disco C: casi lleno en PC-prueba'", p![]).unwrap(), 1);
        assert_eq!(val("SELECT count(*) FROM tasks WHERE text LIKE 'Disco D:%'", p![]).unwrap(), 0);
    }
}
