"""Rehace las capturas de docs/screenshots con una empresa inventada: catlan con datos temporales, equipos SNMP de
snmpsim (NAS, switch con LLDP/CDP, SAI e impresora), PCs con Kitty de mentira, incidencias, wiki y racks.

    pip install playwright==1.65.2 snmpsim pysmi cryptography     (usa el Edge de Windows; si no: CAPTURAS_BROWSER=chromium)
    cargo build --release && python tests/capturas.py

Nada sale de la máquina: todo va contra 127.0.0.1 y 192.0.2.x (TEST-NET, nunca responde).
"""
from pathlib import Path
import base64, datetime as dt, json, os, random, shutil, sqlite3, ssl, subprocess, sys, tempfile, time, urllib.request
from playwright.sync_api import sync_playwright

HERE = Path(__file__).resolve().parent.parent
OUT = HERE / "docs" / "screenshots"
BIN = os.environ.get("CATLAN_BIN") or str(HERE / "target" / "release" / ("catlan.exe" if os.name == "nt" else "catlan"))
import sysconfig  # pip --user deja snmpsim fuera del PATH en Windows
SIM = os.environ.get("SNMPSIM_RESPONDER") or shutil.which("snmpsim-command-responder") or shutil.which("snmpsim-command-responder", path=sysconfig.get_path("scripts", f"{os.name}_user"))
if not Path(BIN).exists() or not SIM:
    sys.exit("Hace falta catlan compilado (cargo build --release) y snmpsim (pip install snmpsim pysmi cryptography)")
PORT, SNMP_PORT, PW = 18130, 17330, "capturas-demo"
URL = f"https://127.0.0.1:{PORT}"
random.seed(7)

# --- Equipos SNMP simulados: una comunidad por equipo, todos en el mismo puerto ---
hexs = lambda b: "4x|" + b.hex()
def sysrec(descr, name, oid="1.3.6.1.4.1.8072.3.2.10"):
    return {"1.3.6.1.2.1.1.1.0": f"4|{descr}", "1.3.6.1.2.1.1.2.0": f"6|{oid}", "1.3.6.1.2.1.1.3.0": "67|318400000", "1.3.6.1.2.1.1.5.0": f"4|{name}"}
def ifaces(names, speed=1000):
    r = {}
    for i, n in enumerate(names, 1):
        up = 1 if i <= len(names) - 3 else 2
        for col, v in (("2", f"4|{n}"), ("3", "2|6"), ("5", "66|1000000000"), ("7", "2|1"), ("8", f"2|{up}"), ("10", f"65|{random.randint(10**8, 10**9)}"),
                       ("14", "65|0"), ("16", f"65|{random.randint(10**8, 10**9)}"), ("20", "65|0")):
            r[f"1.3.6.1.2.1.2.2.1.{col}.{i}"] = v
        for col, v in (("1", f"4|{n}"), ("6", f"70|{random.randint(10**10, 10**11)}"), ("10", f"70|{random.randint(10**10, 10**11)}"), ("15", f"66|{speed}"), ("18", "4|")):
            r[f"1.3.6.1.2.1.31.1.1.1.{col}.{i}"] = v
    return r

nas = sysrec("Linux nas-cpd 4.4.302+ #72806 SMP x86_64", "nas-cpd", "1.3.6.1.4.1.8072.3.2.10")
for i, (typ, name, size, used, unit) in enumerate([("2", "Physical memory", 8 << 20, 5 << 20, 1024), ("4", "/volume1", 116_000_000, 79_000_000, 65536),
                                                     ("4", "/volume2", 58_000_000, 17_000_000, 65536)], 1):
    nas.update({f"1.3.6.1.2.1.25.2.3.1.2.{i}": f"6|1.3.6.1.2.1.25.2.1.{typ}", f"1.3.6.1.2.1.25.2.3.1.3.{i}": f"4|{name}",
                f"1.3.6.1.2.1.25.2.3.1.4.{i}": f"2|{unit}", f"1.3.6.1.2.1.25.2.3.1.5.{i}": f"2|{size}", f"1.3.6.1.2.1.25.2.3.1.6.{i}": f"2|{used}"})
nas.update({f"1.3.6.1.2.1.25.3.3.1.2.{196608 + c}": f"2|{v}" for c, v in enumerate((12, 18, 9, 15))})
S = "1.3.6.1.4.1.6574."
nas.update({S + "1.1.0": "2|1", S + "1.2.0": "2|41", S + "1.3.0": "2|1", S + "1.4.1.0": "2|1", S + "1.4.2.0": "2|1"})
for d in range(4):
    nas.update({f"{S}2.1.1.2.{d}": f"4|Disco {d + 1}", f"{S}2.1.1.5.{d}": "2|1", f"{S}2.1.1.6.{d}": f"2|{36 + d}"})
nas.update({f"{S}3.1.1.2.0": "4|Volume 1", f"{S}3.1.1.3.0": "2|1", f"{S}3.1.1.2.1": "4|Volume 2", f"{S}3.1.1.3.1": "2|1"})
nas.update(ifaces(["eth0", "eth1", "eth2", "eth3", "bond0"]))

L, LM, LL, C, F, A = ("1.0.8802.1.1.2.1.4.1.1", "1.0.8802.1.1.2.1.4.2.1", "1.0.8802.1.1.2.1.3.7.1", "1.3.6.1.4.1.9.9.23.1.2.1.1",
                      "1.3.6.1.2.1.17.7.1.2.2.1.2", "1.3.6.1.2.1.4.22.1.2")
sw = sysrec("Cisco IOS Software, C2960X Software (C2960X-UNIVERSALK9-M), Version 15.2(7)E8", "sw-core-01", "1.3.6.1.4.1.9.1.1208")
sw.update(ifaces([f"Gi1/0/{n}" for n in range(1, 13)]))
sw.update({f"1.3.6.1.2.1.17.1.4.1.2.{n}": f"2|{n}" for n in range(1, 13)})
sw.update({"1.3.6.1.2.1.25.3.3.1.2.1": "2|14", "1.3.6.1.2.1.99.1.1.1.1.1": "2|8", "1.3.6.1.2.1.99.1.1.1.3.1": "2|0",
           "1.3.6.1.2.1.99.1.1.1.4.1": "2|38", "1.3.6.1.2.1.47.1.1.1.1.7.1": "4|Chasis"})
nb = [  # puerto, MAC, nombre, puerto remoto, capacidades LLDP, IP
    (1, "0050569a0010", "srv-app-01", "eth0", 0x80, "10.20.0.21"), (2, "0050569a0011", "srv-dc-01", "Ethernet0", 0x80, "10.20.0.10"),
    (3, "001132aa0001", "nas-cpd", "eth0", 0x80, "10.20.0.30"), (4, "0050569a0002", "sw-planta-1", "Gi1/0/48", 0x20, "10.20.0.3"),
    (5, "0050569a0003", "sw-planta-2", "Gi1/0/48", 0x20, "10.20.0.4")]
for i, (p, mac, name, rp, caps, ip) in enumerate(nb, 1):
    sw.update({f"{LL}.3.{p}": f"4|Gi1/0/{p}", f"{L}.5.0.{p}.{i}": hexs(bytes.fromhex(mac)), f"{L}.7.0.{p}.{i}": f"4|{rp}", f"{L}.9.0.{p}.{i}": f"4|{name}",
               f"{L}.12.0.{p}.{i}": hexs(bytes([caps, 0])), f"{LM}.3.0.{p}.{i}.1.4.{ip}": "2|2"})
sw.update({f"{C}.4.6.1": hexs(bytes([10, 20, 0, 1])), f"{C}.6.6.1": "4|fw-01", f"{C}.7.6.1": "4|GigabitEthernet0/1", f"{C}.9.6.1": hexs(bytes([0, 0, 0, 0x29]))})

ups = sysrec("APC Web/SNMP Management Card (MB:v4.1.0 PF:v6.9.6) Smart-UPS 1500", "sai-cpd", "1.3.6.1.4.1.318.1.3.27")
ups.update({"1.3.6.1.2.1.33.1.2.1.0": "2|2", "1.3.6.1.2.1.33.1.2.3.0": "2|46", "1.3.6.1.2.1.33.1.2.4.0": "2|100",
            "1.3.6.1.2.1.33.1.4.1.0": "2|3", "1.3.6.1.2.1.33.1.4.4.1.5.1": "2|34"})
prn = sysrec("Brother NC-8300h, Firmware Ver.1.10, MFC-L8900CDW series", "imp-planta-1", "1.3.6.1.4.1.2435.2.3.9.1")
for i, (name, lvl) in enumerate([("Tóner negro", 62), ("Tóner cian", 38), ("Tóner magenta", 7), ("Tóner amarillo", 81), ("Unidad de tambor", 54)], 1):
    prn.update({f"1.3.6.1.2.1.43.11.1.1.6.1.{i}": f"4|{name}", f"1.3.6.1.2.1.43.11.1.1.8.1.{i}": "2|100", f"1.3.6.1.2.1.43.11.1.1.9.1.{i}": f"2|{lvl}"})
for i, (name, typ, lvl) in enumerate([("Bandeja 1", 4, 180), ("Bandeja 2", 4, 420), ("Bandeja manual", 5, 30)], 1):
    prn.update({f"1.3.6.1.2.1.43.8.2.1.2.1.{i}": f"2|{typ}", f"1.3.6.1.2.1.43.8.2.1.9.1.{i}": "2|500" if typ == 4 else "2|50",
                f"1.3.6.1.2.1.43.8.2.1.10.1.{i}": f"2|{lvl}", f"1.3.6.1.2.1.43.8.2.1.18.1.{i}": f"4|{name}"})

key = lambda o: [int(x) for x in o.split(".")]
simdir = tempfile.mkdtemp()
for community, rec in (("nas", nas), ("switch", sw), ("sai", ups), ("impresora", prn)):
    Path(simdir, community + ".snmprec").write_text("".join(f"{o}|{rec[o]}\n" for o in sorted(rec, key=key)), encoding="utf-8")
sim = subprocess.Popen([SIM, "--data-dir", simdir, f"--agent-udpv4-endpoint=127.0.0.1:{SNMP_PORT}"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)

data = tempfile.mkdtemp()
srv = subprocess.Popen([BIN], env={**os.environ, "CATLAN_DATA": data, "CATLAN_PORT": str(PORT), "CATLAN_PASSWORD": PW, "CATLAN_SYSLOG_PORT": "0"},
                       stdout=subprocess.DEVNULL, stderr=subprocess.STDOUT)
ctx = ssl.create_default_context(); ctx.check_hostname = False; ctx.verify_mode = ssl.CERT_NONE
AUTH = {"Authorization": "Basic " + base64.b64encode(f"admin:{PW}".encode()).decode(), "Content-Type": "application/json"}

def api(path, method="GET", body=None, auth=True):
    req = urllib.request.Request(f"{URL}/api/{path}", None if body is None else json.dumps(body).encode(),
                                 AUTH if auth else {"Content-Type": "application/json"}, method=method)
    with urllib.request.urlopen(req, context=ctx, timeout=30) as r:
        return json.loads(r.read() or b"null")

try:
    for _ in range(100):
        try: urllib.request.urlopen(f"{URL}/kitty.json", context=ctx, timeout=2); break
        except OSError: time.sleep(0.1)
    else: raise SystemExit("catlan no arranca")

    # --- Personas ---
    grp = api("groups", "POST", [{"name": "Sistemas"}, {"name": "Dirección", "role": "view"}])
    people = api("users", "POST", [{"name": n, "pass": "provisional-demo", "groups": [grp[0]["id"]]} for n in ("ana", "luis", "marta")])
    uid = {u["name"]: u["id"] for u in api("users")}

    # --- Inventario ---
    rows = [("fw-01", "Firewall", "10.20.0.1", "FGT60F0001", "CPD · Rack A", "En uso", "2027-06-30"),
            ("sw-core-01", "Switch", "10.20.0.2", "FOC2231X0AB", "CPD · Rack A", "En uso", "2027-01-15"),
            ("sw-planta-1", "Switch", "10.20.0.3", "FOC2231X0C1", "Planta 1", "En uso", "2026-12-20"),
            ("sw-planta-2", "Switch", "10.20.0.4", "FOC2231X0C2", "Planta 2", "En uso", "2026-12-20"),
            ("srv-dc-01", "Servidor", "10.20.0.10", "CZ2140ABCD", "CPD · Rack A", "En uso", "2028-03-01"),
            ("srv-app-01", "Servidor", "10.20.0.21", "CZ2140ABCE", "CPD · Rack A", "En uso", "2028-03-01"),
            ("nas-cpd", "NAS", "10.20.0.30", "2090PDN123456", "CPD · Rack A", "En uso", "2027-09-10"),
            ("sai-cpd", "SAI", "10.20.0.40", "AS1234567890", "CPD · Rack A", "En uso", "2026-12-12"),
            ("imp-planta-1", "Impresora", "10.20.1.50", "E78123A1N", "Planta 1 · Pasillo", "En uso", "2027-04-01"),
            ("imp-planta-2", "Impresora", "10.20.2.50", "E78123A2N", "Planta 2 · Pasillo", "En uso", "2025-11-01"),
            ("ap-planta-1", "Punto de acceso", "10.20.1.5", "Q2XX-AB12", "Planta 1", "En uso", ""),
            ("ap-planta-2", "Punto de acceso", "10.20.2.5", "Q2XX-AB13", "Planta 2", "En uso", ""),
            ("portatil-repuesto", "Portátil", "", "5CD1234XYZ", "Almacén IT", "En almacén", "2026-12-05")]
    items = api("items", "POST", [dict(zip(("name", "kind", "ip", "serial", "location", "status", "warranty"), r)) for r in rows])
    iid = {i["name"]: i["id"] for i in api("items")}

    # --- Monitor: 127.0.0.x responde; 192.0.2.x (TEST-NET) nunca, para que se vea uno caído ---
    checks = [("127.0.0.1", "Firewall", "fw-01"), ("127.0.0.2", "Switch del CPD", "sw-core-01"), ("127.0.0.3", "Switch planta 1", "sw-planta-1"),
              ("127.0.0.4", "Switch planta 2", "sw-planta-2"), ("127.0.0.10", "Controlador de dominio", "srv-dc-01"),
              ("127.0.0.21", "ERP", "srv-app-01"), ("127.0.0.30", "NAS del CPD", "nas-cpd"), ("127.0.0.40", "SAI del CPD", "sai-cpd"),
              ("127.0.0.50", "Impresora planta 1", "imp-planta-1"), ("192.0.2.50", "Impresora planta 2", "imp-planta-2")]
    api("checks", "POST", [{"host": h, "label": l, "item": iid[n], "every": 10} for h, l, n in checks])
    api("checks", "POST", {"host": "127.0.0.1", "label": "Web de catlan", "kind": "tcp", "port": PORT, "every": 30})

    # --- Hardware por SNMP ---
    base = {"host": "127.0.0.1", "port": SNMP_PORT, "every": 60}
    t0 = time.time()
    while True:  # snmpsim tarda en indexar al arrancar
        try: api("sources/test", "POST", {**base, "kind": "generic", "community": "nas"}); break
        except urllib.error.HTTPError:
            if time.time() - t0 > 120: raise SystemExit("snmpsim no contesta")
            time.sleep(0.5)
    src = {}
    for label, kind, comm, item in (("NAS del CPD", "synology", "nas", "nas-cpd"), ("Switch del CPD", "generic", "switch", "sw-core-01"),
                                    ("SAI del CPD", "sai", "sai", "sai-cpd"), ("Impresora planta 1", "printer", "impresora", "imp-planta-1")):
        src[item] = api("sources", "POST", {**base, "label": label, "kind": kind, "community": comm, "item": iid[item]})["id"]
    topo = api(f"sources/{src['sw-core-01']}/topology", "POST")

    # --- PCs con Kitty ---
    today = dt.date.today()
    pcs = [("PC-RECEPCION", "Windows 11 Pro 23H2", "HP EliteDesk 800 G6", 16, 0.42, [("C:", 512, 188)], "10.20.1.101", 3, True, 1, False, 0),
           ("PC-CONTA-02", "Windows 11 Pro 23H2", "Lenovo ThinkCentre M70q", 16, 0.71, [("C:", 256, 31)], "10.20.1.112", 41, False, 0, False, 2),
           ("PORTATIL-MARTA", "Windows 11 Pro 24H2", "Dell Latitude 5440", 32, 0.35, [("C:", 512, 301)], "10.20.2.130", 6, True, 1, False, 0),
           ("PC-DIRECCION", "Windows 10 Pro 22H2", "HP ProDesk 400 G7", 8, 0.81, [("C:", 256, 22), ("D:", 1000, 610)], "10.20.2.120", 12, True, 0, True, 4)]
    def facts(p, load):
        name, osv, model, mem, used, disks, ip, patch_age, defender, bitlocker, admin, pending = p
        return {"osver": osv, "model": model, "cpu": "Intel(R) Core(TM) i5-10500T CPU @ 2.30GHz", "cores": 12, "load": load,
                "mem_total": mem << 30, "mem_free": int((mem << 30) * (1 - used)), "uptime": random.randint(3600, 9 * 86400), "serial": "CZC" + name[-4:],
                "disks": [{"name": n, "total": t << 30, "free": f << 30} for n, t, f in disks], "ips": [ip], "macs": [f"3c:52:82:{random.randint(16, 255):02x}:1a:{i:02x}" for i in range(1)],
                "patch": {"last": str(today - dt.timedelta(days=patch_age)), "kb": "KB5046633", "reboot": pending > 2, "pending": pending},
                "sec": {"defender": defender, "sigdays": 1 if defender else None, "av": [] if defender else ["ESET Endpoint Security"], "bitlocker": bitlocker, "fwoff": [], "admin": admin}}
    for i, p in enumerate(pcs):
        k = f"{i + 1:064x}"
        body = {"key": k, "ukey": k, "name": p[0], "ip": "", "serial": "CZC" + p[0][-4:], "os": "windows/amd64", "kind": "pc", "every": 1, "secs": 15, "facts": {}, "events": []}
        api("agent", "POST", body, auth=False)
    for a in api("agents"):
        if a["state"] == "pendiente": api(f"agents/{a['id']}", "PUT", {"state": "adoptado"})
    def kitty_round():
        for i, p in enumerate(pcs):
            k = f"{i + 1:064x}"
            api("agent", "POST", {"key": k, "ukey": k, "name": p[0], "ip": p[6], "serial": "CZC" + p[0][-4:], "os": "windows/amd64", "kind": "pc", "every": 1,
                                  "secs": 15, "facts": facts(p, random.randint(5, 45)), "events": [], "apps": {}}, auth=False)
    kitty_round()
    iid = {i["name"]: i["id"] for i in api("items")}

    # --- Rack ---
    rack = api("maps?type=rack&name=" + urllib.parse.quote("Rack A · CPD"), "POST")
    dev = lambda t, h, u, label, item=None, props="": {"id": f"d{u}", "t": t, "h": h, "u": u, "label": label, "item": iid.get(item) if item else None, "props": props}
    rd = {"height": 24, "devices": [dev("patch", 1, 24, "Patch panel 1"), dev("switch", 1, 23, "", "sw-core-01", "Puertos: 48x 1G + 4x SFP+"),
                                    dev("patch", 1, 22, "Patch panel 2"), dev("firewall", 1, 20, "", "fw-01"), dev("server", 2, 16, "", "srv-dc-01", "CPU: Xeon Silver 4310\nRAM: 64 GB"),
                                    dev("server", 2, 13, "", "srv-app-01", "CPU: 2x Xeon Silver 4314\nRAM: 128 GB"), dev("nas", 2, 10, "", "nas-cpd", "Discos: 4x 8 TB (SHR)"),
                                    dev("blank", 1, 9, ""), dev("ups", 2, 2, "", "sai-cpd", "Potencia: 1500 VA"), dev("pdu", 1, 1, "PDU")]}
    cur = api(f"maps/{rack['id']}")
    api(f"maps/{rack['id']}", "PUT", {"name": "Rack A · CPD", "data": rd, "version": cur.get("version")})

    # --- Incidencias ---
    inc = lambda t, b, pr, st, item=None, who=None: api("incidents", "POST", {"title": t, "body": b, "priority": pr, "status": st,
                                                                           "item": iid.get(item), "assignee": uid.get(who)})["id"]
    i1 = inc("No imprime en la planta 2", "La impresora del pasillo no responde desde esta mañana.", "alta", "en curso", "imp-planta-2", "luis")
    inc("El ERP va lento a primera hora", "Varios usuarios de contabilidad lo notan entre las 8:00 y las 9:00.", "media", "abierta", "srv-app-01", "ana")
    inc("Cambiar tóner magenta", "Queda menos del 10 %.", "baja", "abierta", "imp-planta-1", "marta")
    inc("Renovar certificado del correo", "Caduca en diciembre.", "media", "en espera", None, "ana")
    inc("No llega al disco compartido", "Desde el portátil de Marta no abre \\\\nas-cpd\\compartido.", "alta", "abierta", "PORTATIL-MARTA", "luis")
    inc("Alta de usuario para la nueva contable", "Empieza el lunes: cuenta, correo y acceso al ERP.", "media", "resuelta", None, "marta")
    inc("Caída del switch de la planta 1", "Se reinició solo a las 3:12; volvió en 2 minutos.", "crítica", "resuelta", "sw-planta-1", "ana")
    api(f"incidents/{i1}/notes", "POST", {"text": "Le he hecho ping y no contesta: voy a mirarla."})

    # --- Wiki, caducidades y redes ---
    api("pages", "POST", {"title": "Procedimiento: alta de un usuario", "body": "# Alta de un usuario\n\n1. Crear la cuenta en el dominio.\n2. Darle correo.\n3. Añadir su PC con Kitty.\n\nEl controlador es [[#%d]]." % iid["srv-dc-01"]})
    api("pages", "POST", {"title": "VLANs de la oficina", "body": "# VLANs\n\n| VLAN | Uso | Red |\n|---|---|---|\n| 10 | Servidores | 10.20.0.0/24 |\n| 20 | Planta 1 | 10.20.1.0/24 |\n| 30 | Planta 2 | 10.20.2.0/24 |"})
    for name, kind, days in (("Microsoft 365 Business", "licencia", 74), ("empresa-demo.es", "dominio", 19), ("Certificado del correo", "certificado", 12), ("Soporte del firewall", "soporte", 210)):
        api("expiries", "POST", {"name": name, "kind": kind, "date": str(today + dt.timedelta(days=days))})
    for name, cidr, vlan in (("Servidores", "10.20.0.0/24", "10"), ("Planta 1", "10.20.1.0/24", "20"), ("Planta 2", "10.20.2.0/24", "30")):
        api("subnets", "POST", {"name": name, "cidr": cidr, "vlan": vlan})

    # --- Historial: una semana de lecturas y un mes de pings, para que los gráficos tengan algo ---
    time.sleep(25)  # primeras lecturas de SNMP y del monitor
    kitty_round()
    db = sqlite3.connect(Path(data, "catlan.db"), timeout=30)
    now = dt.datetime.now(dt.timezone.utc).replace(tzinfo=None)
    fmt = lambda t: t.strftime("%Y-%m-%d %H:%M:%S")
    for sid, k, label, v, unit in db.execute("SELECT source_id, key, label, value, unit FROM metrics GROUP BY source_id, key").fetchall():
        rows = []
        for n in range(7 * 24 * 6, 0, -1):
            t = now - dt.timedelta(minutes=10 * n)
            day = 0.5 + 0.5 * __import__("math").sin((t.hour - 9) / 24 * 6.283)
            val = v if unit in ("min",) or k.startswith(("sup:", "paper:", "bat")) else max(0.0, v * (0.75 + 0.5 * day) + random.uniform(-1, 1))
            rows.append((sid, fmt(t), k, label, round(val, 1), unit))
        db.executemany("INSERT INTO metrics(source_id, ts, key, label, value, unit) VALUES (?,?,?,?,?,?)", rows)
    for (cid,) in db.execute("SELECT id FROM checks").fetchall():
        down = db.execute("SELECT host LIKE '192.0.2.%' FROM checks WHERE id=?", (cid,)).fetchone()[0]
        db.executemany("INSERT INTO pings(check_id, ts, up, rtt) VALUES (?,?,?,?)",
                       [(cid, fmt(now - dt.timedelta(minutes=5 * n)), 0 if down and n < 40 else 1, None if down and n < 40 else round(random.uniform(0.4, 3.5), 2)) for n in range(288, 0, -1)])
        db.executemany("INSERT INTO pings_h(check_id, hour, n, up, rtt, rtt_min, rtt_max) VALUES (?,?,?,?,?,?,?)",
                       [(cid, (now - dt.timedelta(hours=h)).strftime("%Y-%m-%d %H:00:00"), 360, 360 if not (h % 97 == 5) else 340, 1.2, 0.4, 3.9) for h in range(30 * 24, 24, -1)])
    db.commit(); db.close()

    # --- Capturas ---
    with sync_playwright() as p:
        channel = os.environ.get("CAPTURAS_BROWSER", "msedge")
        browser = p.chromium.launch(channel=None if channel == "chromium" else channel)
        def context(theme="dark", tour=False, **kw):
            c = browser.new_context(ignore_https_errors=True, base_url=URL, device_scale_factor=1.5, locale="es-ES", **kw)
            c.add_init_script(f"localStorage.setItem('catlan', JSON.stringify({{theme: '{theme}', soundOn: false}}));" + ("" if tour else "localStorage.setItem('catlan-tour-1', '1');"))
            pg = c.new_page()
            pg.goto("/")
            pg.get_by_label("Usuario").fill("admin")
            pg.get_by_label("Contraseña").fill(PW)
            pg.get_by_role("button", name="Entrar").click()
            pg.wait_for_selector("#login", state="detached")
            return c, pg
        def shot(pg, route, name, wait=1500):
            if route is not None:
                pg.goto("/#" + route); pg.wait_for_load_state("networkidle")
            pg.wait_for_timeout(wait)
            pg.screenshot(path=str(OUT / f"{name}.png"))
            print("  ", name)

        size = {"viewport": {"width": 1440, "height": 900}}
        c, pg = context(**size)
        shot(pg, "/dash", "dashboard", 2500)
        shot(pg, "/inv", "inventario")
        shot(pg, f"/inv/{iid['sw-core-01']}", "equipo")
        shot(pg, f"/maps/{topo['map']}", "topologia", 2500)
        shot(pg, f"/racks/{rack['id']}", "rack")
        shot(pg, "/monitor", "monitor", 2000)
        shot(pg, "/salud", "salud-kittens", 2000)
        pg.goto("/#/pcs"); pg.wait_for_load_state("networkidle"); pg.get_by_text("PC-CONTA-02").first.click()
        shot(pg, None, "salud-kitty", 2500)
        shot(pg, "/inc", "incidencias")
        shot(pg, "/guia", "wiki-guia")
        shot(pg, "/users", "opciones")
        pg.goto("/#/dash"); pg.wait_for_load_state("networkidle"); pg.wait_for_timeout(1000)
        pg.keyboard.press("Alt+c"); pg.keyboard.type("sw", delay=80)
        shot(pg, None, "buscador", 1200)
        c.close()
        c, pg = context("light", **size); shot(pg, "/dash", "dashboard-claro", 2500); c.close()
        c, pg = context(tour=True, **size); shot(pg, None, "tutorial", 2000); c.close()
        c, pg = context(viewport={"width": 390, "height": 844}, is_mobile=True, has_touch=True); shot(pg, "/dash", "movil", 2500); c.close()
        browser.close()
    print("OK")
finally:
    srv.terminate(); sim.terminate()
