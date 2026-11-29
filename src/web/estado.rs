//! La página de estado: sin sesión, para los usuarios. Solo sale lo que un admin ha marcado: el nombre público de cada
//! servicio del monitor, verde/ámbar/rojo y el título de las incidencias abiertas publicadas. Nada de hosts, IPs,
//! nombres internos ni el detalle de los fallos. Desactivada (por defecto), no existe.
use super::{Ctx, Perm, Route, err, js, r};
use crate::db::{q, val};
use crate::monitor;
use crate::p;
use crate::server::Resp;
use crate::util::{J, bad};
use anyhow::Result;
use serde_json::{Map, Value, json};

pub fn routes() -> Vec<Route> {
    vec![r("GET", "/estado", Perm::Free, |_| page()), r("GET", "/api/status-page", Perm::Admin, |_| Ok(js(200, config()?))), r("PUT", "/api/status-page", Perm::Admin, Ctx::status_put)]
}

/// Lo guardado: {"on": bool, "checks": {"id de la comprobación": "nombre público"}}.
fn saved() -> Value {
    val("SELECT v FROM meta WHERE k='status_page'", p![]).ok().and_then(|v| v.as_str().and_then(|s| serde_json::from_str(s).ok())).unwrap_or(json!({}))
}

/// Para el admin: cada comprobación del monitor con su nombre interno y, si sale, el público.
fn config() -> Result<Value> {
    let s = saved();
    let checks: Vec<Value> = q(&format!("{} ORDER BY COALESCE(NULLIF(c.label, ''), i.name, c.host) COLLATE NOCASE", monitor::CHECKS), p![])?
        .into_iter()
        .map(|c| {
            let name = [c.s("label"), c.s("item_name"), c.s("host")].into_iter().find(|s| !s.is_empty()).unwrap_or("");
            json!({"id": c["id"], "name": name, "public": s["checks"][c.i("id").unwrap_or(0).to_string()]})
        })
        .collect();
    Ok(json!({"on": s["on"] == true, "checks": checks}))
}

impl Ctx {
    fn status_put(&mut self) -> Result<Resp> {
        let b = self.body()?;
        let Some(on) = b.get("on").and_then(Value::as_bool) else { return bad("on: true o false") };
        let mut names = Map::new();
        for c in b.get("checks").and_then(Value::as_array).map_or(&[][..], Vec::as_slice) {
            let (Some(id), Some(name)) = (c.get("id").and_then(Value::as_i64), c.get("name").and_then(Value::as_str).map(str::trim)) else {
                return bad("cada servicio: id y nombre");
            };
            if !(1..=80).contains(&name.chars().count()) {
                return bad("el nombre público va de 1 a 80 caracteres");
            }
            names.insert(id.to_string(), name.into());
        }
        let v = json!({"on": on, "checks": names});
        q("INSERT OR REPLACE INTO meta(k, v) VALUES('status_page', ?)", p![v.to_string()])?;
        self.log("editar", "status_page", 0, "Página de estado", &v)?;
        Ok(js(200, config()?))
    }
}

/// Lo que se escribe tal cual entre etiquetas o en un atributo.
fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}

const CSS: &str = ":root{color-scheme:light dark;--ok:#1a7f37;--warn:#9a5b00;--bad:#c62828}\
    @media(prefers-color-scheme:dark){:root{--ok:#4ac26b;--warn:#e3a33b;--bad:#ff6b6b}}\
    body{font:16px/1.5 system-ui,sans-serif;max-width:640px;margin:0 auto;padding:24px 16px}h1{font-size:1.4em}h2{font-size:1.1em}\
    ul{list-style:none;padding:0}li{display:flex;justify-content:space-between;gap:12px;padding:10px 0;border-bottom:1px solid #8884}\
    .ok{color:var(--ok)}.warn{color:var(--warn)}.bad{color:var(--bad)}b::before{content:'\\25CF  '}small{opacity:.7}";

fn page() -> Result<Resp> {
    let s = saved();
    if s["on"] != true {
        return Ok(err(404, "no existe"));
    }
    let mut rows: Vec<(&str, &str, &str)> = vec![];
    let checks = q("SELECT id, state, mute_until, mute_from FROM checks", p![])?;
    for c in &checks.rows {
        let Some(name) = s["checks"][c.i("id").unwrap_or(0).to_string()].as_str() else { continue };
        let (cls, txt) = match c.s("state") {
            "up" => ("ok", "Funciona"),
            _ if monitor::muted(c) => ("warn", "En mantenimiento"),
            "down" => ("bad", "Caído"),
            _ => ("warn", "Sin datos"),
        };
        rows.push((name, cls, txt));
    }
    rows.sort_by_key(|r| r.0.to_lowercase());
    let incs = q("SELECT title FROM incidents WHERE status_page = 1 AND status NOT IN ('resuelta', 'cerrada') ORDER BY id DESC LIMIT 20", p![])?;
    let (cls, sum) = if rows.iter().any(|r| r.1 == "bad") {
        ("bad", "Hay servicios caídos")
    } else if rows.iter().any(|r| r.1 == "warn") || !incs.is_empty() {
        ("warn", "Algunos servicios tienen problemas")
    } else {
        ("ok", "Todo funciona")
    };
    let mut h = format!(
        "<!doctype html><html lang=\"es\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
         <meta http-equiv=\"refresh\" content=\"60\"><title>Estado de los servicios</title><style>{CSS}</style></head><body>\
         <h1>Estado de los servicios</h1><p class=\"{cls}\"><b>{sum}</b></p>"
    );
    if !incs.is_empty() {
        h += "<h2>Incidencias abiertas</h2><ul>";
        for i in &incs.rows {
            h += &format!("<li>{}</li>", esc(i.s("title")));
        }
        h += "</ul><h2>Servicios</h2>";
    }
    h += "<ul>";
    for (name, cls, txt) in &rows {
        h += &format!("<li><span>{}</span><b class=\"{cls}\">{txt}</b></li>", esc(name));
    }
    h += &format!("</ul><p><small>Actualizado: {} · se refresca sola cada minuto</small></p></body></html>", crate::util::local("%d/%m/%Y %H:%M"));
    Ok(Resp::new(200, h.into_bytes(), "text/html; charset=utf-8")
        .header("Cache-Control", "no-store")
        .header("Content-Security-Policy", "default-src 'none'; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::test_init;

    #[test]
    fn pagina_de_estado() {
        test_init();
        q("DELETE FROM meta WHERE k='status_page'", p![]).unwrap();
        assert_eq!(page().unwrap().code, 404); // desactivada por defecto
        let a = q("INSERT INTO checks(host, label, state) VALUES('10.9.8.7', 'srv-interno-01', 'up')", p![]).unwrap().lastrowid;
        q("INSERT INTO checks(host, label, state) VALUES('db.secreto.local', 'bd-oculta', 'down')", p![]).unwrap(); // no marcada
        let c = q("INSERT INTO checks(host, label, state) VALUES('10.9.8.6', 'erp', 'down')", p![]).unwrap().lastrowid;
        q("INSERT INTO incidents(title, status_page) VALUES('Correo lento <script>', 1), ('incidencia interna', 0)", p![]).unwrap();
        q("INSERT INTO incidents(title, status, status_page) VALUES('ya resuelta', 'resuelta', 1)", p![]).unwrap();
        let on = json!({"on": true, "checks": {a.to_string(): "Correo <b>\"&'", c.to_string(): "ERP"}}).to_string();
        q("INSERT INTO meta(k, v) VALUES('status_page', ?)", p![on]).unwrap();
        let r = page().unwrap();
        let h = String::from_utf8(r.body).unwrap();
        assert_eq!(r.code, 200);
        assert!(r.headers.iter().any(|(k, v)| k == "Content-Security-Policy" && v.starts_with("default-src 'none'")));
        assert!(h.contains("Correo &lt;b&gt;&quot;&amp;&#39;") && h.contains("ERP</span><b class=\"bad\">Caído"), "{h}");
        assert!(h.contains("Correo lento &lt;script&gt;") && !h.contains("<script"), "{h}");
        for no in ["10.9.8.7", "10.9.8.6", "srv-interno-01", "db.secreto.local", "bd-oculta", "incidencia interna", "ya resuelta"] {
            assert!(!h.contains(no), "{no} en {h}");
        }
        q("DELETE FROM meta WHERE k='status_page'", p![]).unwrap();
    }
}
