// ── Equipo IT: contraseñas, procedimientos, automatización, cumplimiento y nota de la red ──
const RULE_EV = {down: 'Cae un equipo', disk: 'Un disco pasa del umbral'}, RULE_AC = {incident: 'Abrir incidencia', task: 'Crear tarea'};
const STATE_PILL = {ok: ['ok', 'cumple'], warn: ['warn', 'revisar'], bad: ['bad', 'no cumple']};
const pill = s => `<span class="pill ${STATE_PILL[s][0]}"><i></i>${STATE_PILL[s][1]}</span>`;
const hasSteps = body => /^\s*[-*+] \[[ xX]\] .+$/m.test(body || '');

// Credenciales: la lista de un equipo (item) o todas. Pinta en el, sin nada si el gestor está desactivado y es la ficha.
async function credsCard(el, item) {
  const v = await api('vault');
  if (!v.on || !v.totp) {
    el.innerHTML = item ? '' : empty('key', v.on ? 'Activa tu verificación en dos pasos' : 'Gestor de contraseñas desactivado',
      v.on ? 'Las contraseñas del equipo solo se ven con 2FA. Actívala en <a href="#/cuenta">Mi cuenta</a>.' : 'Un administrador lo activa en Administración → Automatización (necesita tener la 2FA activada).');
    return;
  }
  const [list, gs, items] = await Promise.all([api('secrets' + (item ? '?item=' + item : '')), api('groups'), item ? [] : api('items')]);
  const ro = ME.readonly;
  el.innerHTML = `<section class="card pad${item ? ' mt' : ''}"><h3 class="card-t">${ui('key', 15)}Credenciales <span class="count">${list.length}</span>
      ${ro ? '' : `<button class="btn ghost sm" id="${item ? 'cr-add' : 'add'}" style="margin-left:auto">${ui('plus', 14)}Añadir</button>`}</h3>
    ${list.length ? `<table class="tbl kv"><tbody>${list.map(s => `<tr data-id="${s.id}"><td><b>${esc(s.name)}</b>${!item && s.item_name ? `<br><a class="small" href="#/inv/${s.item}">${esc(s.item_name)}</a>` : ''}${s.grp_name ? ` <span class="dim small">· solo ${esc(s.grp_name)}</span>` : ''}</td>
        <td class="mono small">${esc(s.user)}</td><td class="small hide-m">${s.url ? `<a href="${esc(s.url)}" target="_blank" rel="noopener">${esc(s.url)}</a>` : ''}</td>
        <td style="white-space:nowrap;text-align:right">${ro ? '' : `<button class="btn sm" data-a="see">${ui('eye', 14)}Ver</button>`}<button class="btn icon ghost sm" data-a="more" aria-label="Más acciones">${ui('more', 16)}</button></td></tr>`).join('')}</tbody></table>`
      : '<p class="muted small">Ninguna todavía. Se guardan cifradas; verlas pide el código de tu app y queda registrado.</p>'}</section>`;
  const form = async (s = {}) => {
    const f = await dialog(`<h3>${s.id ? 'Editar credencial' : 'Nueva credencial'}</h3><div class="fields">
      <div class="field"><label for="cr-n">Nombre</label><input id="cr-n" name="name" value="${esc(s.name || '')}" placeholder="admin del switch, iDRAC…" required autofocus maxlength="120"></div>
      <div class="field"><label for="cr-u">Usuario</label><input id="cr-u" name="user" class="mono" value="${esc(s.user || '')}" autocomplete="off"></div>
      <div class="field"><label for="cr-p">Contraseña${s.id ? ' <span class="dim">· en blanco, se queda la que hay</span>' : ''}</label><input id="cr-p" name="password" type="password" autocomplete="new-password"${s.id ? '' : ' required'}></div>
      <div class="field"><label for="cr-w">Dirección</label><input id="cr-w" name="url" class="mono" value="${esc(s.url || '')}" placeholder="https://192.168.1.2"></div>
      ${item ? '' : `<div class="field"><label for="cr-i">Equipo</label><select id="cr-i" name="item"><option value="">Ninguno</option>${items.map(i => `<option value="${i.id}"${i.id === s.item ? ' selected' : ''}>${esc(i.name)}</option>`).join('')}</select></div>`}
      <div class="field"><label for="cr-g">Quién la ve</label><select id="cr-g" name="grp"><option value="">Todos los que tienen 2FA</option>${gs.map(g => `<option value="${g.id}"${g.id === s.grp ? ' selected' : ''}>Solo ${esc(g.name)} (y admins)</option>`).join('')}</select></div>
      <div class="field"><label for="cr-no">Notas</label><textarea id="cr-no" name="notes" rows="3">${esc(s.notes || '')}</textarea></div></div>`, {ok: 'Guardar'});
    if (!f) return;
    const d = Object.fromEntries(f), num = x => x ? +x : null;
    try { await api('secrets' + (s.id ? '/' + s.id : ''), s.id ? 'PUT' : 'POST', {...d, item: item || num(d.item), grp: num(d.grp)}); } catch { return; }
    toast('Credencial guardada'); credsCard(el, item);
  };
  const add = el.querySelector(item ? '#cr-add' : '#add'); if (add) add.onclick = () => form();
  el.querySelectorAll('tr[data-id]').forEach(tr => {
    const s = list.find(x => x.id === +tr.dataset.id);
    if (!ro) tr.querySelector('[data-a="see"]').onclick = async () => {
      const f = await dialog(`<h3>Ver «${esc(s.name)}»</h3><p>Queda registrado que la has visto.</p>
        <div class="field"><label for="cr-c">Código de tu app de autenticación</label><input id="cr-c" name="code" inputmode="numeric" autocomplete="one-time-code" pattern="[0-9 ]{6,7}" maxlength="7" required autofocus></div>`, {ok: 'Ver'});
      if (!f) return;
      let pw; try { ({password: pw} = await api(`secrets/${s.id}/reveal`, 'POST', {code: f.get('code')})); } catch { return; }
      const close = dialog(`<h3>${esc(s.name)}</h3>${s.user ? `<p class="small">Usuario: <code>${esc(s.user)}</code></p>` : ''}<p><code style="user-select:all;font-size:16px;word-break:break-all">${esc(pw)}</code></p>
        <p class="small muted">Se oculta en 30 segundos.</p>`, {ok: 'Copiar y cerrar'});
      const dl = [...document.querySelectorAll('dialog')].at(-1), t = setTimeout(() => dl?.close(), 30000); // no se queda en pantalla
      if (await close) copy(pw);
      clearTimeout(t);
    };
    tr.querySelector('[data-a="more"]').onclick = e => menu(e.currentTarget, [
      ...(ro ? [] : [['Editar', () => form(s), {icon: 'edit'}]]),
      ['Quién la ha visto', async () => { const log = await api(`log?kind=secret&ref=${s.id}`); dialog(`<h3>Historial de «${esc(s.name)}»</h3><div class="scroll" style="max-height:50vh">${timeline(log)}</div>`, {ok: 'Cerrar'}); }, {icon: 'clock'}],
      ...(ro ? [] : ['-', ['Borrar', async () => { if (await ask('¿Borrar esta credencial?', `«${esc(s.name)}» no se puede recuperar.`)) { await api('secrets/' + s.id, 'DELETE'); toast('Credencial borrada'); credsCard(el, item); } }, {icon: 'trash', danger: true}]])]);
  });
}

// Procedimientos: una página con «- [ ] paso» se ejecuta; cada ejecución guarda quién marcó cada paso y cuándo
async function procsCard(el, page) {
  const list = await api(`pages/${page.id}/procs`), ro = ME.readonly;
  el.innerHTML = `<section class="card pad mt no-print"><h3 class="card-t">${ui('check', 15)}Ejecuciones <span class="count">${list.length}</span>
      ${ro ? '' : `<button class="btn pri sm" id="pr-new" style="margin-left:auto">${ui('play', 14)}Ejecutar procedimiento</button>`}</h3>
    ${list.length ? list.map(p => { const st = JSON.parse(p.steps), n = st.filter(s => s.who).length; return collapsible(`${esc(p.title)} <span class="pill ${p.done ? 'ok' : 'warn'}"><i></i>${p.done ? 'hecho' : `${n}/${st.length}`}</span> <span class="dim small">· ${esc(p.who)}, ${esc(ago(p.created))}</span>`,
      `<ul class="rel" data-p="${p.id}">${st.map((s, i) => `<li><label style="display:flex;gap:8px;align-items:center"><input type="checkbox" data-i="${i}"${s.who ? ' checked' : ''}${ro ? ' disabled' : ''}>
        <span>${esc(s.text)}${s.who ? ` <span class="dim small">· ${esc(s.who)}, ${esc(when(s.ts))}</span>` : ''}</span></label></li>`).join('')}</ul>`, {open: !p.done}); }).join('')
      : '<p class="muted small">Pulsa «Ejecutar procedimiento» para hacerlo paso a paso: se guarda quién marca cada paso y cuándo.</p>'}</section>`;
  el.querySelector('#pr-new') && (el.querySelector('#pr-new').onclick = async () => {
    const f = await dialog(`<h3>Ejecutar «${esc(page.title)}»</h3><div class="field"><label for="pr-t">Para qué o para quién</label><input id="pr-t" name="title" maxlength="120" placeholder="Alta de Ana García, tóner de la 2ª planta…" autofocus></div>`, {ok: 'Empezar'});
    if (!f) return;
    try { await api(`pages/${page.id}/procs`, 'POST', {title: f.get('title')}); } catch { return; }
    procsCard(el, page);
  });
  el.querySelectorAll('ul[data-p] input').forEach(cb => cb.onchange = async () => {
    try { await api('procs/' + cb.closest('ul').dataset.p, 'PUT', {step: +cb.dataset.i, done: cb.checked}); } catch { cb.checked = !cb.checked; return; }
    procsCard(el, page);
  });
}

Object.assign(views, {
  async boveda() {
    crumbs([['Contraseñas']]);
    app.innerHTML = head('Contraseñas del equipo', 'Cifradas, con 2FA y registro de quién las ve') + '<div id="creds"></div>';
    await credsCard($('#creds'), null);
  },

  async auto() {
    crumbs([['Administración', '#/opts'], ['Automatización']]);
    if (!ME.admin) return void (app.innerHTML = empty('cog', 'Solo para administradores'));
    const [v, rules, hooks, us, gs, items] = await Promise.all([api('vault'), api('rules'), api('hooks'), api('users'), api('groups'), api('items')]);
    const hookUrl = t => `${location.origin}/api/hook/${t}`;
    app.innerHTML = head('Administración', 'Lo que afecta a todo catlan · solo administradores') + tabs(TABS.admin)
      + `<section class="card pad"><h3 class="card-t">${ui('key', 16)}Gestor de contraseñas del equipo</h3>
          <p class="small muted" style="margin:0 0 12px">Credenciales de switches, NAS, iDRAC… cifradas y ligadas a la ficha del equipo. Solo las ven usuarios con verificación en dos pasos, cada consulta pide el código de la app y queda en Actividad.
          La clave que las cifra está en <code>data/vault.key</code>, fuera de la base de datos: <b>guárdala aparte</b>, sin ella una copia restaurada no abre las contraseñas.</p>
          ${v.totp ? `<button class="btn ${v.on ? '' : 'pri'}" id="v-tog">${v.on ? 'Desactivar' : 'Activar'} el gestor de contraseñas</button> ${v.on ? `<a class="btn ghost" href="#/boveda">${ui('key', 15)}Abrir</a>` : ''}`
            : `<p class="pill warn"><i></i>Para activarlo, activa antes tu verificación en dos pasos en <a href="#/cuenta">Mi cuenta</a>.</p>`}</section>
        <section class="card pad mt"><h3 class="card-t">${ui('sliders', 16)}Reglas «si pasa X, haz Y» <span class="count">${rules.length}</span><button class="btn ghost sm" id="r-add" style="margin-left:auto">${ui('plus', 14)}Nueva regla</button></h3>
          ${rules.length ? `<table class="tbl kv"><tbody>${rules.map(r => `<tr data-id="${r.id}"><td><b>${esc(r.name)}</b>${r.active ? '' : ' <span class="dim small">· pausada</span>'}</td>
            <td class="small">Si ${esc(RULE_EV[r.event].toLowerCase())}${r.event === 'disk' ? ` (${r.threshold} %)` : ''}${r.item_name ? ` en <a href="#/inv/${r.item}">${esc(r.item_name)}</a>` : ''}</td>
            <td class="small">${esc(RULE_AC[r.action])}${r.assignee_name ? ` para ${esc(r.assignee_name)}` : r.grp_name ? ` para ${esc(r.grp_name)}` : ''}${r.action === 'incident' ? ` · ${esc(r.priority)}` : ''}</td>
            <td style="text-align:right"><button class="btn icon ghost sm" data-a="more" aria-label="Más acciones">${ui('more', 16)}</button></td></tr>`).join('')}</tbody></table>`
          : '<p class="muted small">Por ejemplo: si cae el servidor de ficheros, abrir una incidencia crítica para Sistemas; si un disco pasa del 90 %, una tarea en tu tablero. No repite mientras siga abierta.</p>'}</section>
        <section class="card pad mt"><h3 class="card-t">${ui('link', 16)}Webhooks de entrada</h3>
          <p class="small muted" style="margin:0 0 12px">Para que Veeam, Synology (Hyper Backup, Active Backup) o cualquier script avisen a catlan con un POST por https. Si va mal (failed, error, warning…) se abre una incidencia; si va bien queda como evento, y las copias cuentan en Cumplimiento y en la nota de la red.</p>
          <div id="h-url">${hooks.set ? '<p class="small">Hay una URL activa (por seguridad no se vuelve a mostrar).</p>' : '<p class="small">Aún no hay URL.</p>'}</div>
          <button class="btn" id="h-new">${hooks.set ? 'Generar URL nueva (la anterior deja de valer)' : 'Generar URL'}</button>
          ${collapsible('Qué mandar', `<pre class="mono small" style="white-space:pre-wrap">POST /api/hook/&lt;token&gt;
Content-Type: application/json

{"source": "veeam", "title": "Copia diaria", "status": "Failed", "text": "detalle…", "host": "192.168.1.10"}</pre>
            <p class="small muted">Vale también texto plano. <code>host</code> (IP o nombre) liga el aviso a su equipo; <code>"incident": true</code> abre incidencia aunque vaya bien; <code>priority</code>: baja, media, alta o crítica.
            En Veeam, un script de después de la tarea con <code>Invoke-RestMethod</code>; en Synology, Panel de control → Notificación → Webhooks.</p>`, {mini: true})}
          ${hooks.recent.length ? collapsible(`Últimos avisos <span class="count">${hooks.recent.length}</span>`, `<table class="tbl kv"><tbody>${hooks.recent.map(h => `<tr><td class="small mono">${esc(when(h.ts))}</td><td><span class="pill ${h.action === 'ok' ? 'ok' : h.action === 'aviso' ? 'warn' : 'bad'}"><i></i>${esc(h.action)}</span></td>
            <td class="small">${esc(h.who)}: ${esc(h.name)}${h.ref ? ` · <a href="#/inc/${h.ref}">${incId(h.ref)}</a>` : ''}</td></tr>`).join('')}</tbody></table>`) : ''}</section>`;
    $('#v-tog') && ($('#v-tog').onclick = async () => { try { await api('vault', 'PUT', {on: !v.on}); } catch { return; } toast(v.on ? 'Gestor desactivado' : 'Gestor de contraseñas activado'); route(false); });
    $('#h-new').onclick = async () => {
      if (hooks.set && !await ask('¿Generar una URL nueva?', 'Las herramientas que usan la de ahora dejarán de poder avisar hasta que les pongas la nueva.', 'Generar')) return;
      const {token} = await api('hooks', 'POST');
      $('#h-url').innerHTML = `<p class="small">Cópiala ahora: no se vuelve a mostrar.</p><p><code style="user-select:all;word-break:break-all">${esc(hookUrl(token))}</code></p>`;
      copy(hookUrl(token));
    };
    const ruleForm = async (r = {event: 'down', action: 'incident', priority: 'alta', threshold: 90, active: 1}) => {
      const opt = (list, cur) => list.map(([k, n]) => `<option value="${k}"${String(k) === String(cur ?? '') ? ' selected' : ''}>${esc(n)}</option>`).join('');
      const f = await dialog(`<h3>${r.id ? 'Editar regla' : 'Nueva regla'}</h3><div class="fields">
        <div class="field"><label for="r-n">Nombre</label><input id="r-n" name="name" value="${esc(r.name || '')}" required autofocus maxlength="120" placeholder="Caída del servidor de ficheros"></div>
        <div class="field"><label for="r-e">Si…</label><select id="r-e" name="event">${opt(Object.entries(RULE_EV), r.event)}</select></div>
        <div class="field"><label for="r-t">Umbral del disco (%)</label><input id="r-t" name="threshold" type="number" min="1" max="100" value="${+r.threshold}"></div>
        <div class="field"><label for="r-i">En el equipo</label><select id="r-i" name="item"><option value="">Cualquiera</option>${opt(items.map(i => [i.id, i.name]), r.item)}</select></div>
        <div class="field"><label for="r-a">Entonces…</label><select id="r-a" name="action">${opt(Object.entries(RULE_AC), r.action)}</select></div>
        <div class="field"><label for="r-p">Prioridad de la incidencia</label><select id="r-p" name="priority">${opt(['baja', 'media', 'alta', 'crítica'].map(p => [p, p]), r.priority)}</select></div>
        <div class="field"><label for="r-u">Asignar a <span class="dim">· la tarea va a su tablero</span></label><select id="r-u" name="assignee"><option value="">Nadie</option>${opt(us.map(u => [u.id, u.name]), r.assignee)}</select></div>
        <div class="field"><label for="r-g">Grupo de la incidencia</label><select id="r-g" name="grp"><option value="">Ninguno</option>${opt(gs.map(g => [g.id, g.name]), r.grp)}</select></div>
        <label class="small" style="display:flex;gap:6px;align-items:center"><input type="checkbox" name="active"${r.active ? ' checked' : ''}> Activa</label></div>`, {ok: 'Guardar'});
      if (!f) return;
      const d = Object.fromEntries(f), num = x => x ? +x : null;
      try { await api('rules' + (r.id ? '/' + r.id : ''), r.id ? 'PUT' : 'POST', {...d, threshold: +d.threshold, item: num(d.item), assignee: num(d.assignee), grp: num(d.grp), active: f.has('active')}); } catch { return; }
      toast('Regla guardada'); route(false);
    };
    $('#r-add').onclick = () => ruleForm();
    app.querySelectorAll('tr[data-id] [data-a="more"]').forEach(b => {
      const r = rules.find(x => x.id === +b.closest('tr').dataset.id);
      b.onclick = e => menu(e.currentTarget, [['Editar', () => ruleForm(r), {icon: 'edit'}], '-',
        ['Borrar', async () => { if (await ask('¿Borrar la regla?', `«${esc(r.name)}» dejará de actuar.`)) { await api('rules/' + r.id, 'DELETE'); toast('Regla borrada'); route(false); } }, {icon: 'trash', danger: true}]]);
    });
  },

  async cumplimiento() {
    crumbs([['Cumplimiento']]);
    const [c, s] = await Promise.all([api('compliance'), api('score')]);
    app.innerHTML = head('Cumplimiento ENS · RGPD · NIS2', `Informe generado el ${esc(c.generated)} con catlan ${esc(c.version)} · ${c.ok} de ${c.total} apartados cumplen`,
        `<button class="btn" id="cp-print">${ui('print', 16)}Imprimir o guardar en PDF</button>`)
      + `<section class="card pad"><h3 class="card-t">${ui('pulse', 16)}Nota de salud de la red: ${s.score}/100</h3>
          <table class="tbl kv"><tbody>${s.parts.map(p => `<tr><td><b>${esc(p.label)}</b></td><td class="mono small">${p.ok}/${p.total}</td><td class="mono small">${p.pts}/20</td>
            <td class="small">${p.fix ? `${esc(p.fix)} <span class="pill ok"><i></i>+${p.gain}</span>` : '<span class="dim">nada que mejorar</span>'}</td></tr>`).join('')}</tbody></table></section>`
      + c.sections.map(x => `<section class="card pad mt"><h3 class="card-t">${esc(x.title)} ${pill(x.state)}</h3>
          <p class="small dim" style="margin:0 0 6px">${esc(x.refs)}</p><p style="margin:0 0 8px">${esc(x.summary)}</p>
          ${x.rows.length ? `<table class="tbl kv"><tbody>${x.rows.map(r => `<tr><td>${esc(r.name)}</td><td class="small">${esc(r.detail)}</td><td style="text-align:right">${pill(r.state)}</td></tr>`).join('')}</tbody></table>` : ''}</section>`).join('')
      + `<p class="dim small mt">Datos de catlan: inventario, Kitty en cada PC (parches, antivirus, BitLocker, firewall), copias, usuarios, Actividad y Monitor. Es una ayuda para la auditoría, no la sustituye: añade las medidas organizativas (políticas, formación, contratos) que catlan no ve.</p>`;
    $('#cp-print').onclick = () => print();
  },
});
