//! La wiki y Actividad: las páginas, el historial de todo lo que cambia y deshacer un borrado.
use super::{Ctx, Perm, Route, err, js, r};
use crate::db::{self, q};
use crate::p;
use crate::server::Resp;
use crate::util::{Bad, J, bad};
use anyhow::Result;
use serde_json::{Value, json};

pub fn routes() -> Vec<Route> {
    vec![
        r("GET", "/api/pages", Perm::User, Ctx::crud_list),
        r("POST", "/api/pages", Perm::User, Ctx::crud_create),
        r("GET", "/api/pages/{id}", Perm::User, Ctx::crud_get),
        r("PUT", "/api/pages/{id}", Perm::User, Ctx::crud_put),
        r("DELETE", "/api/pages/{id}", Perm::User, Ctx::crud_delete),
        r("GET", "/api/log", Perm::User, Ctx::log_list),
        r("POST", "/api/log/{id}/undo", Perm::User, |c| c.undo(c.param("id").unwrap_or("").parse().map_err(|_| Bad("id no válido".into()))?)),
        // procedimientos: una página con casillas «- [ ] paso» se ejecuta, y cada paso guarda quién y cuándo
        r("GET", "/api/pages/{id}/procs", Perm::User, |c| Ok(js(200, q("SELECT * FROM procs WHERE page=? ORDER BY id DESC LIMIT 50", p![c.id()])?.rows))),
        r("POST", "/api/pages/{id}/procs", Perm::User, Ctx::proc_start),
        r("PUT", "/api/procs/{id}", Perm::User, Ctx::proc_step),
    ]
}

/// Los pasos de un procedimiento: las líneas «- [ ] texto» de la página.
pub fn steps(body: &str) -> Vec<String> {
    body.lines().filter_map(|l| crate::re!(r"^\s*[-*+] \[[ xX]\] (.+)$").captures(l).map(|c| c[1].trim().to_string())).collect()
}

fn undo_table(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "page" => "pages",
        "item" => "items",
        "check" => "checks",
        "expiry" => "expiries",
        "subnet" => "subnets",
        "app" => "apps",
        "map" | "rack" => "maps",
        _ => return None,
    })
}

impl Ctx {
    fn proc_start(&mut self) -> Result<Resp> {
        let Some(pg) = q("SELECT id, title, body FROM pages WHERE id=?", p![self.id()])?.one() else { return Ok(err(404, "no existe")) };
        let st = steps(pg.s("body"));
        if st.is_empty() {
            return bad("la página no tiene pasos: escribe cada uno como «- [ ] paso»");
        }
        let b = self.body()?;
        let title = crate::util::trunc(b.get("title").and_then(Value::as_str).unwrap_or("").trim(), 120);
        let title = if title.is_empty() { pg.s("title").to_string() } else { title };
        let st: Vec<Value> = st.into_iter().map(|t| json!({"text": t, "who": null, "ts": null})).collect();
        let id = q("INSERT INTO procs(page, title, steps, who) VALUES(?,?,?,?)", p![self.id(), &title, json!(st).to_string(), &self.user])?.lastrowid;
        self.log("ejecutar", "page", self.id(), &pg["title"], &json!({"procedimiento": id, "título": title}))?;
        Ok(js(201, q("SELECT * FROM procs WHERE id=?", p![id])?.one()))
    }

    /// Marca o desmarca un paso: {step: n, done: bool}. Con todos marcados, el procedimiento queda hecho.
    fn proc_step(&mut self) -> Result<Resp> {
        let Some(pr) = q("SELECT * FROM procs WHERE id=?", p![self.id()])?.one() else { return Ok(err(404, "no existe")) };
        let b = self.body()?;
        let (Some(n), Some(done)) = (b.get("step").and_then(Value::as_u64), b.get("done").and_then(Value::as_bool)) else { return bad("step y done") };
        let mut st: Vec<Value> = serde_json::from_str(pr.s("steps")).unwrap_or_default();
        let Some(s) = st.get_mut(n as usize) else { return bad("ese paso no existe") };
        s["who"] = if done { json!(self.user) } else { Value::Null };
        s["ts"] = if done { json!(crate::util::utc("%Y-%m-%d %H:%M:%S")) } else { Value::Null };
        let all = st.iter().all(|s| !s["who"].is_null());
        q("UPDATE procs SET steps=?, done=CASE WHEN ? THEN COALESCE(done, CURRENT_TIMESTAMP) END WHERE id=?", p![json!(st).to_string(), all, self.id()])?;
        if all && pr["done"].is_null() {
            self.log("completar", "page", &pr["page"], &pr["title"], &json!({"procedimiento": self.id()}))?;
        }
        Ok(js(200, q("SELECT * FROM procs WHERE id=?", p![self.id()])?.one()))
    }

    /// Lo último que ha pasado, o lo de una cosa (?kind=item&ref=3).
    fn log_list(&mut self) -> Result<Resp> {
        let (w, a) = match (self.qs.get("kind"), self.qs.get("ref")) {
            (Some(k), Some(r)) => {
                let Ok(r) = r[0].parse::<i64>() else { return bad("ref no válido") };
                ("WHERE kind=? AND ref=?", p![&k[0], r])
            }
            _ => ("", p![]),
        };
        Ok(js(200, q(&format!("SELECT * FROM log {w} ORDER BY id DESC LIMIT 300"), a)?.rows))
    }

    /// Vuelve a crear lo borrado con la foto que quedó en Actividad, con su mismo id (los ids no se reutilizan).
    fn undo(&self, lid: i64) -> Result<Resp> {
        let e = q("SELECT * FROM log WHERE id=?", p![lid])?.one();
        let Some((e, t)) = e.filter(|e| e.s("action") == "borrar").and_then(|e| undo_table(e.s("kind")).map(|t| (e, t))) else {
            return Ok(err(400, "eso no se puede deshacer"));
        };
        let d: Value = serde_json::from_str(e.s("data")).unwrap_or(json!({}));
        if !q(&format!("SELECT 1 FROM {t} WHERE id=?"), p![&e["ref"]])?.is_empty() {
            return Ok(err(409, "ya existe otra vez"));
        }
        if t == "maps" {
            // sin la imagen de fondo: esa no queda en Actividad
            let name = d.get("name").and_then(Value::as_str).unwrap_or("Mapa");
            q("INSERT INTO maps(id, name, mime, image, data) VALUES(?, ?, '', ?, ?)", p![&e["ref"], name, Vec::<u8>::new(), d.get("data").cloned().unwrap_or(json!({})).to_string()])?;
        } else {
            let cols: Vec<String> = db::columns(t)?.into_iter().filter(|c| c != "id" && d.get(c).is_some()).collect();
            let mut args = p![&e["ref"]];
            args.extend(cols.iter().map(|c| db::jv(&d[c])));
            q(&format!("INSERT INTO {t}(id{}) VALUES(?{})", cols.iter().map(|c| format!(", {c}")).collect::<String>(), ", ?".repeat(cols.len())), args)?;
        }
        self.log("restaurar", e.s("kind"), &e["ref"], &e["name"], &d)?;
        Ok(js(200, json!({"kind": e["kind"], "id": e["ref"]})))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn pasos_de_un_procedimiento() {
        let b = "# Alta\n- [ ] Crear usuario en el dominio\n  * [x] Dar correo\ntexto suelto\n- [] no es paso\n";
        assert_eq!(super::steps(b), vec!["Crear usuario en el dominio", "Dar correo"]);
    }
}
