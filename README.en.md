<div align="center">

<h1><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/logo/kit/catlan-horizontal-dark.svg">
  <img src="docs/logo/kit/catlan-horizontal.svg" width="300" alt="catlan">
</picture></h1>

**The IT team's best friend, a cat.** Monitoring, inventory, network, racks, tickets, PCs, passwords and wiki in a single web app:
one binary, self-hosted and 100 % local.

![Version](https://img.shields.io/badge/version-2.4.1-blue)
![Rust](https://img.shields.io/badge/made%20in-Rust-b7410e)
![Binary](https://img.shields.io/badge/server-single%20binary-success)
![Data](https://img.shields.io/badge/data-only%20on%20your%20server-1f9d6a)
![License](https://img.shields.io/badge/license-GPL--3.0-blue)
[![Testers wanted](https://img.shields.io/badge/wanted-testers%20with%20real%20hardware-ff69b4)](#test-it-on-your-hardware)

[Español](README.md) · **English**

<img src="docs/screenshots/dashboard.png" alt="catlan dashboard" width="100%">

</div>

> [!NOTE]
> **The web interface is in Spanish.** Menu and button names are kept in Spanish here (with their English meaning next
> to them) so you can find them on screen.

## What is it?

catlan is the web app of a sysadmin team, with **everything linked by each device's ID**: its inventory record, where it
sits in the rack, which diagram it's in, which wiki pages mention it, whether it's up, how its disks are doing, which
switch port it's on and which tickets it has open. With a history of every change.

- **A single binary.** The web app, SQLite and the Kitty installers are inside. No Python, Node or separate database:
  copy it to a folder and run it.
- **Fully local.** One database in `data/`. No cloud, no external accounts, no analytics or telemetry; the web app
  loads nothing from the Internet.
- **Secure by default.** Always HTTPS (with its own certificate if you don't provide one), two-factor authentication,
  domain login, and crypto from RustCrypto and rustls.
- **Kitty on every PC.** A cat in the tray so users can reach IT, and for IT, the PC's status, patches, software and
  remote control.

> [!TIP]
> **Got a switch, a NAS, a UPS or an AD at hand?** Almost all the network code has only been tested with simulators.
> [Try it and tell us](#test-it-on-your-hardware): anyone who finds a bug goes on the [hall of fame](HALL_OF_FAME.md). 🏆

## What's new in 2.4

- **IT team password manager**: switch, NAS or iDRAC credentials, encrypted and linked to the device's page. It only
  works with **two-factor authentication**; every lookup asks for the code and is logged.
- **ENS · GDPR · NIS2 compliance**: an audit-ready report, printable to PDF, built from what catlan and Kitty already know.
- **Checklist procedures**: wiki pages with `- [ ] step` can be run, recording who did each step and when.
- **"If X happens, do Y" rules**: a device goes down or a disk fills up → automatic ticket or task.
- **Inbound webhooks**: Veeam, Synology or any script can open tickets or log events in catlan.
- **Network health score** (0-100) on the dashboard, with what would raise it most.
- **Kitty in Rust**, as a Windows service and without PowerShell.

Everything, version by version, in [CHANGELOG.md](CHANGELOG.md).

## Features

The web app is organized in groups, like its sidebar.

### Vigilancia (Monitoring)

| | |
|---|---|
| <img src="docs/screenshots/monitor.png" alt="Monitor"> | **Monitor** · ping, TCP ports, websites, SSL certificates and DNS every few seconds. Alerts on screen, with a **sound per device**, and by email, Telegram or webhook (Slack, Teams, Discord…). If a switch goes down, it alerts about the switch, not everything behind it. Monthly **uptime** and **maintenance windows** to mute or schedule downtime. |
| <img src="docs/screenshots/salud-kittens.png" alt="Hardware"> | **Hardware** · temperatures, disks, fans, RAID and ports over **SNMP v2c and v3** (Synology, QNAP, Cisco, HP/Aruba, Ubiquiti, MikroTik…), **UPS** (UPS-MIB), **printers** (toner, drums and trays) and Hikvision recorders, with charts up to 90 days. Per-port traffic with saturation alerts and a **daily config backup** over SSH. |
| | **Syslog** · catlan listens on UDP 514 and each device's messages show on its page (30 days). |
| | **Tráfico (Traffic)** · top senders, top receivers and applications (HTTPS, DNS, RDP…), from your routers' and switches' **NetFlow, IPFIX and sFlow**, with inventory names. |
| | **Caducidades (Expirations)** · licences, domains, certificates, contracts and warranties, alerting 30 days before and on the day. |

### Servicio (Service desk)

| | |
|---|---|
| <img src="docs/screenshots/incidencias.png" alt="Tickets"> | **Incidencias (Tickets)** · priority, status, assigned person or group, follow-ups and child tickets, as a list or a **board**. Tickets opened from Kitty come with the **PC card** (CPU, disk, patches, security) and a **chat** with the user. Critical ones alert through your channels. |
| | **Mis tareas (My tasks)** · your tickets, tasks and personal notes on one board. |
| <img src="docs/screenshots/salud-kitty.png" alt="A PC with Kitty"> | **PCs (Kitty)** · each PC's status (CPU, memory, disks, Event Viewer), **patches** and **security traffic light** (antivirus, firewall, BitLocker), **remote control** with the user's permission, **announcements** to the Kitty window, PowerShell **scripts**, **software** via winget, installed-software inventory and **wake the PC** (Wake-on-LAN). |
| | **Status page** · `/estado`, no login: green, amber or red for the services you pick and the tickets you publish. Off by default; never shows hosts or IPs. |

### Infraestructura (Infrastructure)

| | |
|---|---|
| <img src="docs/screenshots/inventario.png" alt="Inventory"> | **Inventario (Inventory)** · devices with IP, serial number, location, status and warranty. Add them by hand, in bulk or by **discovering the network** (ping, SNMP and DNS), bulk edits and CSV export. |
| <img src="docs/screenshots/equipo.png" alt="Device page"> | **Device page** · copy IP, instant ping, open its web UI, its status and everything that mentions it: pages, diagrams, racks, tickets and syslog. |
| | **Redes (IPAM)** · subnets with free and used IPs, scanning, **conflicts** (duplicate IP or a device not in the inventory) and **new devices** showing up on the network. |
| | **Contraseñas (Passwords)** · the IT team's credentials, **encrypted** (key kept outside the database) and linked to each device, per group. **Two-factor only**: it can't be enabled without it, and every lookup asks for the app code and is logged in Activity and in the device's history. |
| <img src="docs/screenshots/rack.png" alt="Rack"> | **Racks** · cabinets U by U, with annotatable switch ports, patch panels and PDUs. |
| <img src="docs/screenshots/topologia.png" alt="Automatic topology"> | **Esquemas de red (Network diagrams)** · diagrams with icons and **automatic topology**: catlan reads a switch's LLDP, CDP and MAC table and draws what's on each port. **Live**, with each link's status and traffic. |

### Conocimiento y Ajustes (Knowledge and settings)

| | |
|---|---|
| <img src="docs/screenshots/wiki-guia.png" alt="Wiki"> | **Wiki** · Markdown procedures with a visual editor and images. `[[#id]]` links a device, `[[INC-n]]` a ticket and `[[Page]]` another page. Pages marked for self-help are **suggested by Kitty** to users. With `- [ ] step` lines a page becomes a **procedure** you run, recording who did each step and when. Ships with the **catlan guide**, which updates itself as long as you don't edit it. |
| | **Actividad (Activity)** · who changed what, with a snapshot of every version and **undo** (`Ctrl+Z`) on delete. |
| | **Cumplimiento (Compliance)** · an **ENS, GDPR and NIS2** report with the relevant articles: inventory, patches and unsupported Windows, antivirus, BitLocker, firewall, backups, 2FA, remote and password access, tickets and warranties. Print it or save it as PDF. |
| <img src="docs/screenshots/buscador.png" alt="Search"> | **Search** (`Alt+C` or `/`) · searches everything; `W:` wiki, `U:` devices, `T:` tickets and `L:` **where a MAC or IP is**. |
| <img src="docs/screenshots/opciones.png" alt="Administration"> | **Administración (Administration)** · users and groups (edit or view-only), domain login, alerts with a test button, status page, backups, updates and catlan's own health under **Sistema** (System). Under **Automatización** (Automation): the password manager, **"if X, do Y" rules** (device down or disk full → ticket or task) and **inbound webhooks** for Veeam, Synology or scripts. Under **Mi cuenta** (My account): profile picture, two-factor, theme and help. |

Plus: a customizable **dashboard** (drag, resize, line, bar or pie charts) with the **network health score**, a guided **tutorial**, a warning when two
people edit the same thing, light and dark theme, and a mobile-friendly layout.

<p align="center">
  <img src="docs/screenshots/dashboard-claro.png" width="64%" alt="Light theme">
  &nbsp;
  <img src="docs/screenshots/movil.png" width="22%" alt="On mobile">
</p>

## Quick start

With Docker:

```bash
git clone https://github.com/TRristan/catlan.git
cd catlan
docker compose up -d
```

To skip building, use the published image `ghcr.io/trristan/catlan:latest` (in `docker-compose.yml`, replace `build: .`
with `image:`), or download the Linux or Windows binary from [Releases](https://github.com/TRristan/catlan/releases).

Or build it with Rust 1.85 or newer ([rustup.rs](https://rustup.rs)):

```bash
cargo build --release              # the server: target/release/catlan (catlan.exe on Windows)
cargo build --release -p kitty     # Windows only: kitty.exe, the PC program
./target/release/catlan
```

The binary needs nothing else: copy it anywhere, with `kitty.exe` next to it if you use it. Data goes to `data/`,
next to it.

Open **https://localhost:8080**, accept the certificate (catlan prints its fingerprint at startup) and log in with
**admin / admin**: it asks you to change the password first thing.

Forgot your password? An admin sets one under **Administración → Usuarios y grupos** (Users and groups). If you're the
only one, on the server (no need to stop catlan):

```bash
catlan restablecer admin          # or: docker compose exec catlan catlan restablecer admin
```

It prints a temporary password, removes that user's two-factor and closes their sessions.

## The first 10 minutes

<img src="docs/screenshots/tutorial.png" alt="Guided tutorial" width="100%">

1. **On first login**, a tutorial walks you through each sidebar group (replay it under **Mi cuenta → Ayuda**, My
   account → Help). The **Guía de catlan** (catlan guide), under Conocimiento, has the details.
2. **Your team**: under **Administración → Usuarios y grupos** paste a list of names and hand out *edit* or
   *view-only* groups. Or connect your domain ([how](#domain-users-ldap-and-oidc)).
3. **Alerts**: under **Administración → General**, your email, a Telegram bot or a webhook, then «Enviar aviso de
   prueba» (send test alert).
4. **Inventario → Descubrir red** (Discover network) with your range (e.g. `10.0.0.0/24`) and add what it finds.
5. **Monitor**: «Vigilar» (Watch) whatever can't go down.
6. **Hardware → Añadir equipo** (Add device) with the IP and SNMP community of your NAS, switch, UPS or printer. From
   a switch, **Dibujar topología** (Draw topology).
7. **PCs (Kitty)**: under **Inventario → Añadir con Kitty** (Add with Kitty) download `kitty.exe` on the PC, open it,
   click **Conectar este PC** (Connect this PC) and approve it when it asks to join.

## Kitty: catlan's cat on every PC

<p align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/logo/kitty/kit/kitty-horizontal-dark.svg">
  <img src="docs/logo/kitty/kit/kitty-horizontal.svg" width="240" alt="Kitty">
</picture>
</p>

**Kitty** is a single `kitty.exe` (Rust, no PowerShell) served by catlan itself under **Inventario → Añadir con
Kitty**. Open it, **Conectar este PC** finds catlan on the network and installs it in `Program Files\Kitty` as a
**Windows service** (starts with the PC, and Windows restarts it if it stops), pinned to catlan's certificate. For many
PCs (GPO, RMM, a .bat), as administrator: `kitty.exe instalar https://catlan:8080 FINGERPRINT` (the exact line, with the
fingerprint, is in that same dialog). An admin approves each PC; until then it sends nothing and can't open tickets.

**For IT**
- **Status every 15 s**: name, OS, model, CPU, memory, disks, IPs, uptime and serial number. Every 5 minutes, the
  **Event Viewer** errors and criticals (with user paths masked); a critical one triggers an alert.
- **Patches** (last, pending, reboot pending; alert after 30 days unpatched) and a **security traffic light**.
- **Software**: installs and updates the apps you pick via winget and, if you enable it, inventories what's installed
  (searchable with Alt+C).
- **Remote control** over WebSocket (main screen, mouse, keyboard and files up to 20 MB), PowerShell **scripts** as
  SYSTEM and **Wake-on-LAN**.
- **Self-updates** with the `kitty.exe` catlan serves, checking its sha256.

**For the user**
- A **cat in the tray**: «¿Qué está fallando?» (What's wrong?) opens a ticket, with a screenshot if they want, and
  suggests wiki pages as they type.
- **Mis avisos** (My tickets): their tickets' status and a **chat** with IT. IT **announcements** ("email will be down
  from 2 to 3 pm") open the window on their own.
- Remote control **always asks** («¿Permitir?», auto-declined after 60 s) and a bar with a **cut off** button shows
  while it lasts.
- Kitty sends no users, processes or files. Only a catlan admin can close it.

On **Linux**, `curl … /kitty.sh | sudo sh` (same window) sends status and the journal every 5 minutes, without a
window or remote control. To remove it: `sudo sh /usr/local/lib/kitty-agent.sh quitar`.

<details>
<summary>Remove Kitty from a Windows PC</summary>

In a console as administrator:

```
"%ProgramFiles%\Kitty\kitty.exe" desinstalar
```
</details>

catlan serves `kitty.exe` if it's **next to its binary** or in its data folder (in Docker, in `/data`).

## Your data and security

- Everything lives in **`data/catlan.db`** (SQLite, WAL mode) on your server. catlan **only connects** to what you ask
  it to watch or read and to your alert channels.
- **Always HTTPS**: without `CATLAN_CERT`, it creates a certificate in `data/tls.pem` and prints its fingerprint at
  startup and under **Administración → Sistema**. The Kitty command carries that fingerprint, so nobody on the network
  can impersonate catlan.
- Passwords with PBKDF2-SHA256 (600,000 iterations), attempt limits per IP and per user, and **two-factor
  authentication** (TOTP).
- SNMP, SSH and alert credentials never leave through the web app; the downloadable backup **is encrypted** with a
  password.
- The **password manager** encrypts with the key in `data/vault.key`, which isn't in the database: a copy of the
  database alone reveals nothing. It only works with 2FA, and the webhook URL is stored as a hash.

What catlan protects, what it doesn't, and how to report a security bug: [SECURITY.md](SECURITY.md).

## Domain users (LDAP and OIDC)

Under **Administración → General → Inicio de sesión con el dominio** (Domain login):

- **Active Directory**, **LDAPS only**: server (`ldaps://dc1.company.local`) and domain. catlan binds as the user
  themselves (`john`, `john@company.local` or `COMPANY\john`) and reads their groups; no service account needed. If
  the domain controller's certificate isn't from a known CA, paste its SHA-256 fingerprint.
- **OIDC** (Entra ID, Google Workspace, Keycloak…): issuer, client id and secret; the redirect URI is the one catlan
  shows (`…/api/sso/callback`). Authorization code flow with PKCE. In Entra, enable the "groups claim"; Google sends no
  groups, so its email domain counts as the group `@company.com`.
- **Groups with access**, one per line: `domain group | catlan group` or `domain group | admin`. Anyone in none of them
  can't log in.
- **Local users can always log in**, `admin` included, even if the domain doesn't answer. Domain sessions last 12 hours.

## Upgrading catlan

> [!WARNING]
> Back up `data/` before upgrading (catlan also saves a copy before touching the database).

Under **Administración → Sistema → Actualizaciones** (Updates): **Buscar actualizaciones** (Check for updates) looks at
[Releases](https://github.com/TRristan/catlan/releases), **Actualizar ahora** (Update now) downloads, checks the sha256
and restarts, and **Actualizar solo** (Auto-update) does it once a day. catlan only contacts GitHub when you ask. On
Docker, update the image. With systemd, set `Restart=on-failure`.

Anything that needs manual action bumps the major version and is in the [CHANGELOG](CHANGELOG.md). Moving to 2.0, for
instance, means reinstalling Kitty on the PCs (same command).

<details>
<summary>Coming from version 1.0 in Python</summary>

Same database, users, passwords, encrypted backups, web app and API. Stop catlan, back up `data/`, put the `catlan`
binary in the folder where `catlan.py` was (or point to it with `CATLAN_DATA`) and run it: it applies the missing
migrations after saving a copy. `python catlan.py restablecer` becomes `catlan restablecer`, and `descifrar` likewise.
Paste the Kitty line on each PC again to move to the new program; the device record is kept.
</details>

## Configuration

Everything is configured from the web app. Optionally, with environment variables:

| Variable | Default | What it does |
|---|---|---|
| `CATLAN_PORT` | `8080` | Port (HTTPS and HTTP on the same one) |
| `CATLAN_DATA` | `data/` next to the binary | Database folder |
| `CATLAN_PASSWORD` | (empty) | Initial `admin` password. Empty: `admin`, to be changed on login |
| `CATLAN_CERT` · `CATLAN_KEY` | (empty) | Your own certificate and key (PEM). Empty: self-signed in `data/tls.pem` |
| `CATLAN_PROXIES` | `127.0.0.1,::1` | Trusted proxies for `X-Forwarded-For` and `X-Forwarded-Proto` |
| `CATLAN_SYSLOG_PORT` | `514` | Syslog UDP port (`0`: off; on Linux, 514 needs root or `CAP_NET_BIND_SERVICE`) |
| `CATLAN_FLOW_PORT` | `0` | NetFlow, IPFIX and sFlow UDP port (typically `2055` or `6343`; `0`: off). Only accepts Hardware device IPs |
| `CATLAN_SMTP_HOST` · `_PORT` · `_USER` · `_PASS` | (empty) · `587` | Alert email (465 = direct SSL). Settings under **Administración → General** take precedence |
| `CATLAN_MAIL_FROM` · `CATLAN_MAIL_TO` | (empty) | Sender and recipients (comma separated) |
| `CATLAN_TELEGRAM_TOKEN` · `CATLAN_TELEGRAM_CHAT` | (empty) | Telegram alerts |
| `CATLAN_WEBHOOK_URL` | (empty) | Slack, Teams, Discord, Mattermost or Google Chat |

## Backups

- **One a day**, automatically, in `data/backups/` (keeps the last 7; listed under **Administración → Sistema**).
- **Administración → Descargar copia de seguridad** (Download backup) gets the whole database encrypted with a password
  you choose (`.catlan`). To restore it, with catlan stopped:

```bash
catlan descifrar catlan-20261120-1800.catlan data/catlan.db
```

> [!IMPORTANT]
> If you use the **password manager**, also back up `data/vault.key` (separately, somewhere safe). Without it, a
> restored backup can't open the stored passwords.

At startup, catlan checks the database, applies missing migrations (with a copy first) and refuses to open one from a
newer version.

## Test it on your hardware

I don't have a closet full of Cisco, MikroTik, UPSes and printers, but you might. What helps most right now:

1. Run catlan (`docker compose up -d`; nothing leaves your network) and point it at whatever you have: **Hardware →
   Añadir equipo** (Add device), **Dibujar topología** (Draw topology) on a switch, config backup over SSH, NetFlow or
   sFlow from your router, your AD over LDAPS, or Kitty on a PC.
2. Open a [real-hardware test report](https://github.com/TRristan/catlan/issues/new?template=prueba-hardware.yml):
   a short form with the model, firmware and what happened. **"It works" helps too**: that's how I know what's tested.
3. Find a bug and you go on the [hall of fame](HALL_OF_FAME.md) with your name, your device and what you found.

Most wanted, because it's only been tested with simulators: **Cisco, HP/Aruba, Ubiquiti and MikroTik** switches (SNMP,
LLDP/CDP and SSH), **UPSes** with a network card, network **printers**, **Hikvision** recorders, **NetFlow, IPFIX and
sFlow** exporters, and real **Active Directory** or **Entra ID**. Security bugs go privately: [SECURITY.md](SECURITY.md).

## Status and known limits

- **Not tested on real hardware**: the SNMP profiles for Cisco, HP/Aruba, Ubiquiti, MikroTik, UPS, printers and
  Hikvision, auto-topology (tested with snmpsim), SSH config backup (simulated server), NetFlow/IPFIX/sFlow
  (hand-crafted packets; v9/IPFIX sampling isn't read) and domain login (fake AD and OIDC).
- Domain: direct AD groups only (no nested), LDAPS only, and in Entra with more than 200 groups the id_token doesn't
  include them.
- The Kitty window and remote control are **Windows only**, and remote control sees only the main screen.
- Kitty software is the same set for every PC (not per group) and only what's in winget.
- A user can kill `kitty.exe` from Task Manager; status reporting continues (the SYSTEM service does it) and the window
  comes back at the next login.
- UPS over SNMP only: NUT-only devices aren't supported yet.
- The Docker image doesn't include `kitty.exe`: copy it to `/data`.
- Inbound webhooks are HTTPS only: if the tool rejects catlan's self-signed certificate, give catlan your own
  (`CATLAN_CERT`) or put it behind a proxy. Tested with simulated requests, not with Veeam or Synology.
- The compliance report covers the technical side catlan can see; it doesn't replace the audit or organizational measures.
- The API isn't documented (no OpenAPI) and may change.

## Performance

With `python tests/carga.py <devices> <seconds>`: fake Kittys sending their status over HTTPS every 15 s, on a
16-thread Windows 11 PC, client and catlan on the same machine, 90 s per run:

| PCs with Kitty | Reports/s | Errors | Median · p99 latency | catlan CPU (100 % = one core) | Memory |
|---|---|---|---|---|---|
| 500 | 33 | 0 | 5 ms · 29 ms | 7 % (max 11 %) | 15 MB |
| 1,000 | 67 | 0 | 5 ms · 30 ms | 15 % (max 24 %) | 17 MB |
| 3,000 | 200 | 0 | 7 ms · 32 ms | 54 % (max 64 %) | 19 MB |

Excludes the monitor and technicians using the web app, and isn't measured on small machines (Raspberry Pi, 1 vCPU
VM): repeat it on your hardware before going past a few hundred devices. Metric history is deleted after 7 days and
hourly averages after 400; change it under **Administración → Sistema → Cuánto se guarda** (Data retention).

## Development

```text
src/          the server (Rust: tokio + hyper + axum)
  web/          the API: one route table per area, with each route's permission
  monitor.rs    checks, alerts, SLA, syslog, IPAM and new devices
  snmp.rs       SNMP v2c and v3 (hand-written BER, USM auth and privacy)
  health.rs     per-vendor profiles (UPS, printers…), interfaces, topology and Kitty
  flows.rs      NetFlow v5/v9, IPFIX and sFlow v5 collector
  configs.rs    config backup over SSH, with versions and diff
  sso.rs        LDAPS and OIDC
  remote.rs     the remote control relay
  ui/           the web app (dependency-free HTML, CSS and JS); build.rs bundles it into one page inside the binary
kitty/        Kitty (kitty.exe, installs itself) and the Linux installer (kitty.sh)
tests/        API tests against the binary (Python) and browser tests (Playwright)
docs/         screenshots and the catlan and Kitty logos
```

```bash
cargo test                           # internals: BER, AES and USM (official vectors), TOTP, encrypted backups, SLA…
cargo build --release
python tests/test_catlan.py          # full API against the binary (fake SMTP, webhook and SNMP)
pip install snmpsim pysmi cryptography
python tests/test_snmpv3.py          # SNMPv3 against snmpsim, all 7 auth/privacy combinations
python tests/test_topologia.py       # auto-topology (LLDP, CDP, MAC, ARP) against snmpsim
python tests/carga.py 1000 90        # load: 1,000 Kittys every 15 s for 90 s
python tests/capturas.py             # regenerates docs/screenshots with a made-up company (Playwright + snmpsim)
```

GitHub Actions builds and runs everything on every change (the server on Linux, Kitty on Windows). To publish a
version: bump it in `Cargo.toml` and create the tag (`git tag vX.Y.Z && git push --tags`); Actions publishes the
binaries with their `SHA256SUMS`.

## License

[GPL-3.0](LICENSE): you can use, study, modify and share it; if you distribute a modified version, it must also be
GPL-3.0 and come with its source.
