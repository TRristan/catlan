//! Gestor de contraseñas del equipo IT: credenciales de equipos (switch, NAS, iDRAC…) cifradas y ligadas a su ficha.
//! Solo con 2FA: no se activa si quien lo activa no la tiene, y sin 2FA no se ve ni la lista. Cada contraseña que se
//! muestra pide el código de la app en ese momento y queda en Actividad (quién y cuándo). La clave que cifra está en
//! data/vault.key, fuera de la BD: una copia de la BD sola no descubre ninguna contraseña.
use super::{Ctx, Perm, Route, err, js, no_content, r};
use crate::config::DATA;
use crate::crypto::{seal, token_hex, totp_ok, unseal};
use crate::db::{q, val};
use crate::p;
use crate::server::Resp;
use crate::util::{J, bad, py_str, trunc};
use anyhow::Result;
use serde_json::{Value, json};

pub fn routes() -> Vec<Route> {
    vec![
        r("GET", "/api/vault", Perm::User, Ctx::vault_get),
        r("PUT", "/api/vault", Perm::Admin, Ctx::vault_put),
        r("GET", "/api/secrets", Perm::User, Ctx::secrets_list),
        r("POST", "/api/secrets", Perm::User, Ctx::secret_save),
        r("PUT", "/api/secrets/{id}", Perm::User, Ctx::secret_save),
        r("DELETE", "/api/secrets/{id}", Perm::User, Ctx::secret_delete),
        r("POST", "/api/secrets/{id}/reveal", Perm::User, Ctx::secret_reveal),
    ]
}

fn on() -> Result<bool> {
    Ok(val("SELECT v FROM meta WHERE k='vault_on'", p![])?.as_str() == Some("1"))
}

/// La clave de la bóveda: se crea la primera vez. Sin ella, lo guardado no se puede abrir.
fn key() -> Result<String> {
    let f = DATA.join("vault.key");
    if let Ok(k) = std::fs::read_to_string(&f) {
        return Ok(k.trim().to_string());
    }
    let k = token_hex(32);
    std::fs::write(&f, &k)?;
    Ok(k)
}

const SEE: &str = "(s.grp IS NULL OR ?1 OR s.grp IN (SELECT group_id FROM members WHERE user_id = ?2))";

impl Ctx {
    fn totp(&self) -> Result<String> {
        Ok(val("SELECT totp FROM users WHERE id=?", p![self.uid()])?.as_str().unwrap_or("").to_string())
    }

    /// Activada y quien pregunta con 2FA; si no, la respuesta que toca.
    fn vault_gate(&self) -> Result<Option<Resp>> {
        if !on()? {
            return Ok(Some(err(403, "el gestor de contraseñas está desactivado (Administración)")));
        }
        if self.totp()?.is_empty() {
            return Ok(Some(err(403, "activa la verificación en dos pasos en Mi cuenta para usar el gestor de contraseñas")));
        }
        Ok(None)
    }

    fn vault_get(&mut self) -> Result<Resp> {
        Ok(js(200, json!({"on": on()?, "totp": !self.totp()?.is_empty()})))
    }

    fn vault_put(&mut self) -> Result<Resp> {
        let Some(want) = self.body()?.get("on").and_then(Value::as_bool) else { return bad("on: true o false") };
        if want && self.totp()?.is_empty() {
            return Ok(err(403, "activa antes tu verificación en dos pasos (Mi cuenta): sin 2FA no se puede activar el gestor de contraseñas"));
        }
        if want {
            key()?;
        }
        q("INSERT OR REPLACE INTO meta(k, v) VALUES('vault_on', ?)", p![if want { "1" } else { "0" }])?;
        self.log(if want { "activar" } else { "desactivar" }, "vault", 0, "Gestor de contraseñas", &json!({}))?;
        self.vault_get()
    }

    fn secrets_list(&mut self) -> Result<Resp> {
        if let Some(no) = self.vault_gate()? {
            return Ok(no);
        }
        let item = self.qs.get("item").and_then(|v| v[0].parse::<i64>().ok());
        let rows = q(
            &format!(
                "SELECT s.id, s.item, s.name, s.user, s.url, s.grp, s.notes, s.updated, i.name AS item_name, g.name AS grp_name FROM secrets s \
                 LEFT JOIN items i ON i.id = s.item LEFT JOIN groups g ON g.id = s.grp WHERE {SEE} AND (?3 IS NULL OR s.item = ?3) \
                 ORDER BY i.name COLLATE NOCASE, s.name COLLATE NOCASE"
            ),
            p![self.admin, self.uid(), item],
        )?;
        Ok(js(200, rows.rows))
    }

    /// La fila si quien pregunta puede verla.
    fn secret(&self) -> Result<Option<crate::util::Row>> {
        Ok(q(&format!("SELECT s.id, s.name, s.item, i.name AS item_name FROM secrets s LEFT JOIN items i ON i.id = s.item WHERE s.id=?3 AND {SEE}"), p![self.admin, self.uid(), self.id()])?.one())
    }

    fn secret_save(&mut self) -> Result<Resp> {
        if let Some(no) = self.vault_gate()? {
            return Ok(no);
        }
        let b = self.body()?;
        let txt = |k: &str, n: usize| b.get(k).filter(|v| !v.is_null()).map(|v| trunc(py_str(v).trim(), n)).unwrap_or_default();
        let opt = |k: &str| b.get(k).and_then(Value::as_i64);
        let (name, pw) = (txt("name", 120), b.get("password").and_then(Value::as_str).unwrap_or(""));
        let (user, url, notes, item, grp) = (txt("user", 200), txt("url", 500), txt("notes", 4000), opt("item"), opt("grp"));
        if !url.is_empty() && !url.starts_with("https://") && !url.starts_with("http://") {
            return bad("la dirección empieza por http:// o https://");
        }
        if name.is_empty() {
            return bad("ponle un nombre (por ejemplo «admin del switch»)");
        }
        if pw.len() > 4000 {
            return bad("contraseña demasiado larga");
        }
        let snap = json!({"name": name, "user": user, "url": url, "item": item, "grp": grp}); // nunca la contraseña
        let id = if self.req.method == "POST" {
            if pw.is_empty() {
                return bad("escribe la contraseña");
            }
            let id = q("INSERT INTO secrets(item, name, user, url, grp, notes, data) VALUES(?,?,?,?,?,?,?)", p![item, &name, &user, &url, grp, &notes, seal(pw.as_bytes(), &key()?)])?.lastrowid;
            self.log("crear", "secret", id, &name, &snap)?;
            id
        } else {
            let Some(_) = self.secret()? else { return Ok(err(404, "no existe")) };
            let id = self.id();
            q("UPDATE secrets SET item=?, name=?, user=?, url=?, grp=?, notes=?, updated=CURRENT_TIMESTAMP WHERE id=?", p![item, &name, &user, &url, grp, &notes, id])?;
            if !pw.is_empty() {
                // vacía: se queda la que había
                q("UPDATE secrets SET data=? WHERE id=?", p![seal(pw.as_bytes(), &key()?), id])?;
            }
            self.log("editar", "secret", id, &name, &json!({"name": name, "user": user, "url": url, "item": item, "grp": grp, "contraseña nueva": !pw.is_empty()}))?;
            id
        };
        Ok(js(if self.req.method == "POST" { 201 } else { 200 }, json!({"id": id})))
    }

    fn secret_delete(&mut self) -> Result<Resp> {
        if let Some(no) = self.vault_gate()? {
            return Ok(no);
        }
        let Some(s) = self.secret()? else { return Ok(err(404, "no existe")) };
        q("DELETE FROM secrets WHERE id=?", p![self.id()])?;
        self.log("borrar", "secret", self.id(), &s["name"], &json!({"item": s["item"]}))?;
        Ok(no_content())
    }

    /// La contraseña en claro, con el código de la app de ahora. Queda en Actividad.
    fn secret_reveal(&mut self) -> Result<Resp> {
        if let Some(no) = self.vault_gate()? {
            return Ok(no);
        }
        let code = self.body()?.get("code").map(py_str).unwrap_or_default();
        let who = format!("vault:{}", self.uid());
        if super::recent(&who) >= 5 {
            return Ok(err(429, "demasiados códigos incorrectos: espera 15 minutos"));
        }
        if !totp_ok(&self.totp()?, &code) {
            super::failed(&who); // 6 cifras: sin límite se acabarían adivinando
            return Ok(err(403, "código de la app incorrecto"));
        }
        let Some(s) = self.secret()? else { return Ok(err(404, "no existe")) };
        let Some((_, data)) = crate::db::blob("SELECT '', data FROM secrets WHERE id=?", p![self.id()])? else { return Ok(err(404, "no existe")) };
        let pw = match unseal(&data, &key()?) {
            Ok(b) => String::from_utf8_lossy(&b).into_owned(),
            Err(_) => return Ok(err(500, "no se puede descifrar: falta o ha cambiado data/vault.key")),
        };
        self.log("ver contraseña", "secret", self.id(), &s["name"], &json!({"item": s["item"], "ip": self.req.ip}))?;
        if let Some(item) = s.i("item") {
            self.log("ver contraseña", "item", item, &s["item_name"], &json!({"credencial": s["name"]}))?; // también en el historial del equipo
        }
        Ok(js(200, json!({"password": pw})))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cifrada_en_la_bd() {
        crate::db::test_init();
        let k = key().unwrap();
        assert_eq!(k, key().unwrap()); // la misma cada vez
        let id = q("INSERT INTO secrets(name, data) VALUES('t', ?)", p![seal(b"Miau-1234", &k)]).unwrap().lastrowid;
        let (_, data) = crate::db::blob("SELECT '', data FROM secrets WHERE id=?", p![id]).unwrap().unwrap();
        assert!(!data.windows(9).any(|w| w == b"Miau-1234"));
        assert_eq!(unseal(&data, &k).unwrap(), b"Miau-1234");
    }
}
