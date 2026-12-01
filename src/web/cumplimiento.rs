//! Cumplimiento (ENS, RGPD, NIS2) y la nota de salud de la red, a partir de lo que catlan ya sabe: inventario, lo que
//! cuentan las Kitty (parches, antivirus, BitLocker, firewall), copias, 2FA, accesos remotos, incidencias y monitor.
use super::{Perm, Route, js, r};
use crate::db::{q, val};
use crate::monitor::{SOURCES, backups};
use crate::p;
use crate::util::{J, Row, local, round};
use anyhow::Result;
use chrono::{NaiveDate, Utc};
use serde_json::{Map, Value, json};

pub fn routes() -> Vec<Route> {
    vec![r("GET", "/api/compliance", Perm::User, |_| Ok(js(200, report()?))), r("GET", "/api/score", Perm::User, |_| Ok(js(200, score()?)))]
}

/// Un PC con Kitty: nombre e info (lo que mandó la última vez).
struct Pc {
    name: String,
    info: Map<String, Value>,
}

fn pcs() -> Result<Vec<Pc>> {
    Ok(q(&format!("{SOURCES} WHERE s.kind='kitty' ORDER BY COALESCE(NULLIF(s.label, ''), i.name, s.host) COLLATE NOCASE"), p![])?
        .into_iter()
        .map(|s| Pc { name: [s.s("label"), s.s("item_name"), s.s("host")].into_iter().find(|x| !x.is_empty()).unwrap_or("").to_string(), info: serde_json::from_str(s.s("info")).unwrap_or_default() })
        .collect())
}

/// Días desde el último parche; None si Kitty no lo ha contado.
fn patch_days(info: &Map<String, Value>) -> Option<i64> {
    let last = info.get("patch")?.get("last")?.as_str()?;
    Some((Utc::now().date_naive() - NaiveDate::parse_from_str(last, "%Y-%m-%d").ok()?).num_days())
}

/// Windows sin actualizaciones de seguridad del fabricante (sin ESU): 7, 8, 8.1 y 10 (fin el 14-10-2025).
pub fn os_eol(descr: &str) -> bool {
    let d = descr.to_lowercase();
    ["windows 7", "windows 8", "windows 10", "windows xp", "windows vista", "server 2008", "server 2012"].iter().any(|w| d.contains(w))
}

fn sec(info: &Map<String, Value>, k: &str) -> Value {
    info.get("sec").and_then(|s| s.get(k)).cloned().unwrap_or(Value::Null)
}

/// Copias de catlan (las de cada día en data/backups) y las que avisan por webhook (Veeam, Synology…): el último
/// resultado de cada origen en 30 días. -> (copia de catlan de hoy o ayer, [(origen, resultado, cuándo, título)]).
fn backup_state() -> Result<(Option<String>, Vec<Row>)> {
    let last = backups()?.last().and_then(|f| std::fs::metadata(f).ok()?.modified().ok()).map(chrono::DateTime::<Utc>::from);
    let own = last.filter(|t| (Utc::now() - *t).num_hours() < 48).map(|t| t.format("%Y-%m-%d %H:%M").to_string());
    let ext = q(
        "SELECT json_extract(data, '$.source') AS source, action AS result, max(ts) AS ts, name AS title FROM log \
         WHERE kind='hook' AND json_extract(data, '$.backup') = 1 AND ts > datetime('now', '-30 days') GROUP BY source ORDER BY source",
        p![],
    )?;
    Ok((own, ext.rows))
}

fn n(sql: &str) -> Result<i64> {
    Ok(val(sql, p![])?.as_i64().unwrap_or(0))
}

fn state(bad: usize, warn: usize) -> &'static str {
    if bad > 0 {
        "bad"
    } else if warn > 0 {
        "warn"
    } else {
        "ok"
    }
}

/// El informe para auditoría: un apartado por control, con sus artículos y la lista de lo que falla.
pub fn report() -> Result<Value> {
    let pcs = pcs()?;
    let mut out = vec![];
    let mut push = |id: &str, title: &str, refs: &str, st: &str, summary: String, rows: Vec<Value>| {
        out.push(json!({"id": id, "title": title, "refs": refs, "state": st, "summary": summary, "rows": rows}));
    };

    let items = n("SELECT count(*) FROM items")?;
    let no_loc = q("SELECT id, name FROM items WHERE trim(location) = '' OR trim(serial) = '' ORDER BY name COLLATE NOCASE", p![])?;
    push(
        "inv",
        "Inventario de activos",
        "ENS op.exp.1 · NIS2 art. 21.2.i · RGPD art. 30 y 32",
        if items == 0 { "bad" } else { state(0, no_loc.len()) },
        format!("{items} equipos en el inventario, {} de ellos con Kitty (inventario automático). {} sin ubicación o sin número de serie.", pcs.len(), no_loc.len()),
        no_loc.iter().map(|r| json!({"name": r["name"], "detail": "Falta ubicación o nº de serie", "state": "warn"})).collect(),
    );

    let mut rows = vec![];
    let (mut b, mut w) = (0, 0);
    for pc in &pcs {
        let descr = pc.info.get("descr").and_then(Value::as_str).unwrap_or("");
        let pend = pc.info.get("patch").and_then(|p| p.get("pending")).and_then(Value::as_i64).unwrap_or(0);
        let (st, detail) = match patch_days(&pc.info) {
            _ if os_eol(descr) => ("bad", format!("{descr}: sin soporte del fabricante")),
            Some(d) if d > 30 => ("bad", format!("Último parche hace {d} días")),
            Some(_) if pend > 0 => ("warn", format!("{pend} actualizaciones pendientes")),
            Some(d) => ("ok", format!("Último parche hace {d} días")),
            None => ("warn", "Kitty no ha contado los parches".into()),
        };
        b += (st == "bad") as usize;
        w += (st == "warn") as usize;
        rows.push(json!({"name": pc.name, "detail": detail, "state": st}));
    }
    push(
        "patch",
        "Actualizaciones de seguridad",
        "ENS op.exp.4 · NIS2 art. 21.2.e",
        state(b, w),
        format!("{} PCs: {b} sin parches de más de 30 días o con un sistema sin soporte, {w} con avisos.", pcs.len()),
        rows,
    );

    let mut per_pc = |id: &str, title: &str, refs: &str, f: &dyn Fn(&Map<String, Value>) -> (&'static str, String)| {
        let rows: Vec<Value> = pcs.iter().map(|pc| f(&pc.info)).zip(&pcs).map(|((st, d), pc)| json!({"name": pc.name, "detail": d, "state": st})).collect();
        let c = |s: &str| rows.iter().filter(|r| r["state"] == s).count();
        let (b, w, ok) = (c("bad"), c("warn"), c("ok"));
        push(id, title, refs, if pcs.is_empty() { "warn" } else { state(b, w) }, format!("{ok} de {} PCs cumplen.", pcs.len()), rows);
    };
    per_pc("av", "Protección frente a código dañino", "ENS op.exp.6 · NIS2 art. 21.2.e", &|i| {
        let other = sec(i, "av").as_array().is_some_and(|a| !a.is_empty());
        match (sec(i, "defender").as_bool(), sec(i, "sigdays").as_i64()) {
            (Some(false), _) if !other => ("bad", "Sin antivirus activo".into()),
            (Some(true), Some(d)) if d > 7 => ("warn", format!("Firmas de hace {d} días")),
            (None, _) if !other => ("warn", "Sin datos".into()),
            _ => ("ok", "Antivirus activo".into()),
        }
    });
    per_pc("crypt", "Cifrado de discos", "ENS mp.eq.3 y mp.si.2 · RGPD art. 32.1.a · NIS2 art. 21.2.h", &|i| match sec(i, "bitlocker").as_i64() {
        Some(0) => ("bad", "BitLocker apagado en el disco del sistema".into()),
        Some(_) => ("ok", "BitLocker activado".into()),
        None => ("warn", "Sin datos".into()),
    });
    per_pc("fw", "Cortafuegos", "ENS mp.com.1 · NIS2 art. 21.2.e", &|i| match sec(i, "fwoff").as_array() {
        Some(a) if !a.is_empty() => ("bad", format!("Apagado: {}", a.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", "))),
        Some(_) => ("ok", "Activado en todos los perfiles".into()),
        None => ("warn", "Sin datos".into()),
    });

    let (own, ext) = backup_state()?;
    let mut rows = vec![
        json!({"name": "Base de datos de catlan", "detail": own.as_ref().map_or("Sin copia en las últimas 48 h".into(), |t| format!("Última copia: {t}")), "state": if own.is_some() { "ok" } else { "bad" }}),
    ];
    rows.extend(
        ext.iter().map(
            |r| json!({"name": r["source"], "detail": format!("{}: {} ({})", r.s("result"), r.s("title"), r.s("ts")), "state": match r.s("result") { "ok" => "ok", "aviso" => "warn", _ => "bad" }}),
        ),
    );
    let c = |s: &str| rows.iter().filter(|r| r["state"] == s).count();
    let (b, w) = (c("bad"), c("warn"));
    push(
        "backup",
        "Copias de seguridad",
        "ENS mp.info.6 · RGPD art. 32.1.c · NIS2 art. 21.2.c",
        state(b, w),
        format!("{} orígenes de copias ({} avisan por webhook a catlan). Para los demás programas de copias, configura su webhook (Administración → Automatización).", rows.len(), ext.len()),
        rows,
    );

    let us = q("SELECT name, totp != '' AS totp, ext != '' AS dom, admin FROM users ORDER BY name COLLATE NOCASE", p![])?;
    let rows: Vec<Value> = us
        .iter()
        .map(|u| {
            let (st, d) = if u.t("totp") {
                ("ok", "Con verificación en dos pasos")
            } else if u.t("dom") {
                ("warn", "Usuario del dominio: la 2FA depende del dominio")
            } else if u.t("admin") {
                ("bad", "Administrador sin verificación en dos pasos")
            } else {
                ("warn", "Sin verificación en dos pasos")
            };
            json!({"name": u["name"], "detail": d, "state": st})
        })
        .collect();
    let c = |s: &str| rows.iter().filter(|r| r["state"] == s).count();
    let vault = val("SELECT v FROM meta WHERE k='vault_on'", p![])?.as_str() == Some("1");
    push(
        "auth",
        "Control de acceso y autenticación",
        "ENS op.acc.5 y op.acc.6 · NIS2 art. 21.2.j · RGPD art. 32.1.b",
        state(c("bad"), c("warn")),
        format!(
            "{} de {} usuarios de catlan con 2FA. Gestor de contraseñas del equipo: {}.",
            c("ok"),
            rows.len(),
            if vault { "activado (cifrado, con 2FA y registro de accesos)" } else { "desactivado" }
        ),
        rows,
    );

    let remote = q("SELECT ts, who, action, name, data FROM log WHERE kind='item' AND action LIKE 'control remoto%' AND ts > datetime('now', '-90 days') ORDER BY id DESC LIMIT 200", p![])?;
    let seen = q("SELECT ts, who, name FROM log WHERE kind='secret' AND action='ver contraseña' AND ts > datetime('now', '-90 days') ORDER BY id DESC LIMIT 200", p![])?;
    let mut rows: Vec<Value> = remote
        .iter()
        .map(|r| {
            let d: Value = serde_json::from_str(r.s("data")).unwrap_or_default();
            json!({"name": format!("{} · {}", r.s("ts"), r.s("name")), "detail": format!("{} por {} ({} min)", r.s("action"), d.s("técnico"), d["minutos"]), "state": "ok"})
        })
        .collect();
    rows.extend(seen.iter().map(|r| json!({"name": format!("{} · {}", r.s("ts"), r.s("name")), "detail": format!("contraseña vista por {}", r.s("who")), "state": "ok"})));
    push(
        "access",
        "Registro de accesos remotos y a credenciales",
        "ENS op.acc.7 y op.exp.8 · NIS2 art. 21.2.i",
        "ok",
        format!("Últimos 90 días: {} sesiones de control remoto (cada una aceptada por el usuario del PC) y {} consultas de contraseñas. Todo queda en Actividad.", remote.len(), seen.len()),
        rows,
    );

    let open = n("SELECT count(*) FROM incidents WHERE status NOT IN ('resuelta', 'cerrada')")?;
    let crit = n("SELECT count(*) FROM incidents WHERE status NOT IN ('resuelta', 'cerrada') AND priority='crítica'")?;
    let last90 = n("SELECT count(*) FROM incidents WHERE created > datetime('now', '-90 days')")?;
    let (checks, down) = (n("SELECT count(*) FROM checks")?, n("SELECT count(*) FROM checks WHERE state='down'")?);
    push(
        "inc",
        "Monitorización y gestión de incidentes",
        "ENS op.mon.1, op.exp.7 · NIS2 art. 21.2.b y art. 23",
        state(crit as usize, down as usize),
        format!("{checks} servicios vigilados ({down} caídos ahora). {last90} incidencias en 90 días; {open} abiertas, {crit} críticas."),
        vec![],
    );

    let rows: Vec<Value> = q("SELECT name, warranty FROM items WHERE warranty != '' AND warranty < date('now') ORDER BY warranty", p![])?
        .iter()
        .map(|r| json!({"name": r["name"], "detail": format!("Garantía caducada el {}", r.s("warranty")), "state": "warn"}))
        .collect();
    push("life", "Ciclo de vida y mantenimiento", "ENS op.exp.4 y mp.eq · NIS2 art. 21.2.e", state(0, rows.len()), format!("{} equipos con la garantía caducada.", rows.len()), rows);

    let ok = out.iter().filter(|s| s["state"] == "ok").count();
    Ok(json!({"generated": local("%Y-%m-%d %H:%M"), "version": crate::config::VERSION, "ok": ok, "total": out.len(), "sections": out}))
}

/// La nota de salud de la red, de 0 a 100: cinco partes de 20 puntos y lo que subiría cada una.
pub fn score() -> Result<Value> {
    let pcs = pcs()?;
    let mut parts = vec![];
    let mut part = |key: &str, label: &str, ok: usize, total: usize, fix: String| {
        let pts = if total == 0 { 20.0 } else { 20.0 * ok as f64 / total as f64 };
        parts.push(json!({"key": key, "label": label, "ok": ok, "total": total, "pts": round(pts, 1), "gain": round(20.0 - pts, 1), "fix": if ok < total { fix } else { String::new() }}));
    };

    let known: Vec<i64> = pcs.iter().filter_map(|p| patch_days(&p.info)).collect();
    let late = known.iter().filter(|d| **d > 30).count();
    part("patch", "Parches", known.len() - late, known.len(), format!("PCs sin parches desde hace más de 30 días: {late}"));

    let (wt, wok) = (n("SELECT count(*) FROM items WHERE warranty != ''")?, n("SELECT count(*) FROM items WHERE warranty != '' AND warranty >= date('now')")?);
    part("warranty", "Garantías", wok as usize, wt as usize, format!("Equipos con la garantía caducada: {}", wt - wok));

    // el último valor de cada disco, con el límite de su equipo
    let disks = q(
        "SELECT m.value, COALESCE(NULLIF(s.disk_max, 0), 90) AS max FROM metrics m JOIN sources s ON s.id = m.source_id \
         WHERE m.key LIKE 'disk:%' AND m.ts = (SELECT max(ts) FROM metrics WHERE source_id = m.source_id)",
        p![],
    )?;
    let full = disks.iter().filter(|d| d.f("value") > d.f("max")).count();
    part("disk", "Discos", disks.len() - full, disks.len(), format!("Discos por encima de su límite: {full}"));

    let (own, ext) = backup_state()?;
    let bok = own.is_some() as usize + ext.iter().filter(|r| r.s("result") == "ok").count();
    part(
        "backup",
        "Copias",
        bok,
        1 + ext.len(),
        if own.is_none() { "La copia diaria de catlan no se ha hecho: revisa el espacio en data/backups".into() } else { "Revisa las copias que fallan (Actividad → webhooks)".into() },
    );

    let (it, mon) = (
        n("SELECT count(*) FROM items WHERE trim(ip) != ''")?,
        n("SELECT count(*) FROM items i WHERE trim(i.ip) != '' AND (EXISTS (SELECT 1 FROM checks WHERE item = i.id) OR EXISTS (SELECT 1 FROM sources WHERE item = i.id))")?,
    );
    part("mon", "Equipos monitorizados", mon as usize, it as usize, format!("Equipos con IP sin vigilar en Monitor ni Hardware: {}", it - mon));

    let total: f64 = parts.iter().filter_map(|p| p["pts"].as_f64()).sum();
    parts.sort_by(|a, b| b["gain"].as_f64().partial_cmp(&a["gain"].as_f64()).unwrap_or(std::cmp::Ordering::Equal));
    Ok(json!({"score": total.round() as i64, "parts": parts}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sistemas_sin_soporte() {
        assert!(os_eol("Microsoft Windows 10 Pro 22H2 (19045)") && os_eol("Windows Server 2012 R2"));
        assert!(!os_eol("Microsoft Windows 11 Pro 24H2") && !os_eol("Windows Server 2022"));
    }

    #[test]
    fn nota_e_informe_con_la_bd_vacia() {
        crate::db::test_init();
        let s = score().unwrap();
        assert!((0..=100).contains(&s["score"].as_i64().unwrap()) && s["parts"].as_array().unwrap().len() == 5);
        assert_eq!(report().unwrap()["sections"].as_array().unwrap().len(), 10);
    }
}
