<div align="center">

<h1><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/logo/kit/catlan-horizontal-dark.svg">
  <img src="docs/logo/kit/catlan-horizontal.svg" width="300" alt="catlan">
</picture></h1>

**El gato amigo de los IT.** Monitor, inventario, red, racks, incidencias, PCs, contraseñas y wiki en una sola web: un ejecutable,
autoalojado y 100 % local.

![Versión](https://img.shields.io/badge/versión-2.4.1-blue)
![Rust](https://img.shields.io/badge/hecho%20en-Rust-b7410e)
![Ejecutable](https://img.shields.io/badge/servidor-un%20solo%20ejecutable-success)
![Datos](https://img.shields.io/badge/datos-solo%20en%20tu%20servidor-1f9d6a)
![Licencia](https://img.shields.io/badge/licencia-GPL--3.0-blue)
[![Se buscan testers](https://img.shields.io/badge/se%20buscan-testers%20con%20hardware%20real-ff69b4)](#pruébalo-en-tu-hardware)

**Español** · [English](README.en.md)

<img src="docs/screenshots/dashboard.png" alt="Dashboard de catlan" width="100%">

</div>

## ¿Qué es?

catlan es la web de un equipo de sistemas con **todo enlazado por el ID de cada equipo**: su ficha del inventario, dónde
está en el rack, en qué esquema sale, qué páginas de la wiki lo mencionan, si responde, cómo van sus discos, en qué
puerto del switch está y qué incidencias tiene abiertas. Con historial de cada cambio.

- **Un solo ejecutable.** La web, SQLite y los instaladores de Kitty van dentro. Nada de Python, Node ni base de datos
  aparte: lo copias a una carpeta y lo arrancas.
- **Todo local.** Una base de datos en `data/`. Sin nube, sin cuentas externas, sin analítica ni telemetría; la web no
  carga nada de Internet.
- **Seguro de serie.** HTTPS siempre (con certificado propio si no le das uno), verificación en dos pasos, login con el
  dominio y criptografía de RustCrypto y rustls.
- **Kitty en cada PC.** Un gato en la bandeja para que los usuarios avisen a IT, y para IT, el estado, los parches,
  los programas y el control remoto del PC.

> [!TIP]
> **¿Tienes un switch, un NAS, un SAI o un AD a mano?** Casi todo lo de red está probado solo con simuladores.
> [Pruébalo y cuéntanos](#pruébalo-en-tu-hardware): quien encuentre un fallo entra en el [muro de la fama](HALL_OF_FAME.md). 🏆

## Novedades de la 2.4

- **Gestor de contraseñas del equipo IT**: credenciales de switches, NAS o iDRAC cifradas y ligadas a la ficha del
  equipo. Solo funciona con **verificación en dos pasos**, cada consulta pide el código y queda registrada.
- **Cumplimiento ENS · RGPD · NIS2**: un informe para la auditoría, listo para PDF, con lo que catlan y Kitty ya saben.
- **Procedimientos con checklist**: las páginas de la wiki con `- [ ] paso` se ejecutan y guardan quién hizo cada paso.
- **Reglas «si pasa X, haz Y»**: si cae un equipo o se llena un disco, incidencia o tarea automática.
- **Webhooks de entrada**: Veeam, Synology o un script abren incidencias o dejan eventos en catlan.
- **Nota de salud de la red** (0-100) en el Dashboard, con lo que más la subiría.
- **Kitty en Rust**, como servicio de Windows y sin PowerShell.

Todo, versión a versión, en [CHANGELOG.md](CHANGELOG.md).

## Funciones

La web va por grupos, como su barra lateral.

### Vigilancia

| | |
|---|---|
| <img src="docs/screenshots/monitor.png" alt="Monitor"> | **Monitor** · ping, puertos TCP, webs, certificados SSL y DNS cada pocos segundos. Avisa en pantalla, con el **sonido de cada equipo**, y por correo, Telegram o webhook (Slack, Teams, Discord…). Si cae un switch, avisa de él y no de todo lo que cuelga de él. **Disponibilidad** mensual y **Mantenimientos** para silenciar o programar paradas. |
| <img src="docs/screenshots/salud-kittens.png" alt="Hardware"> | **Hardware** · temperaturas, discos, ventiladores, RAID y puertos por **SNMP v2c y v3** (Synology, QNAP, Cisco, HP/Aruba, Ubiquiti, MikroTik…), **SAI** (UPS-MIB), **impresoras** (tóner, tambores y bandejas) y grabadores Hikvision, con gráficos de hasta 90 días. Tráfico por puerto con aviso de saturación y **copia diaria de la configuración** por SSH. |
| | **Syslog** · catlan escucha en UDP 514 y lo de cada equipo sale en su ficha (30 días). |
| | **Tráfico** · los que más envían y reciben y las aplicaciones (HTTPS, DNS, RDP…), con **NetFlow, IPFIX y sFlow** de tus routers y switches, con el nombre del inventario. |
| | **Caducidades** · licencias, dominios, certificados, contratos y garantías, con aviso 30 días antes y el mismo día. |

### Servicio

| | |
|---|---|
| <img src="docs/screenshots/incidencias.png" alt="Incidencias"> | **Incidencias** · prioridad, estado, persona o grupo asignado, seguimiento e incidencias hijas, en lista o en **tablero**. Las abiertas desde Kitty traen la **tarjeta del PC** (CPU, disco, parches, seguridad) y un **chat** con el usuario. Las críticas avisan por tus canales. |
| | **Mis tareas** · tus incidencias, tareas y notas personales en un tablero. |
| <img src="docs/screenshots/salud-kitty.png" alt="Un PC con Kitty"> | **PCs (Kitty)** · el estado de cada PC (CPU, memoria, discos, Visor de eventos), **parches** y **semáforo de seguridad** (antivirus, firewall, BitLocker), **control remoto** con permiso del usuario, **avisos** a la ventana de Kitty, **scripts** de PowerShell, **programas** con winget, inventario de lo instalado y **encender el PC** (Wake-on-LAN). |
| | **Página de estado** · `/estado`, sin login: verde, ámbar o rojo de los servicios que elijas y las incidencias que publiques. Apagada por defecto; nunca enseña hosts ni IPs. |

### Infraestructura

| | |
|---|---|
| <img src="docs/screenshots/inventario.png" alt="Inventario"> | **Inventario** · equipos con IP, nº de serie, ubicación, estado y garantía. Altas a mano, en serie o **descubriendo la red** (ping, SNMP y DNS), cambios en lote y exportar a CSV. |
| <img src="docs/screenshots/equipo.png" alt="Ficha de un equipo"> | **Ficha de cada equipo** · copiar IP, ping al momento, abrir su web, su estado y todo lo que lo menciona: páginas, esquemas, racks, incidencias y syslog. |
| | **Redes (IPAM)** · subredes con sus IPs libres y en uso, escaneo, **conflictos** (IP repetida o equipo que no está en el inventario) y **equipos nuevos** que aparecen en la red. |
| | **Contraseñas** · las credenciales del equipo de IT, **cifradas** (clave fuera de la base de datos) y ligadas a la ficha de su equipo, por grupos. **Solo con verificación en dos pasos**: no se activa sin ella, cada consulta pide el código de la app y queda en Actividad y en el historial del equipo. |
| <img src="docs/screenshots/rack.png" alt="Rack"> | **Racks** · armarios U a U, con bocas de switch, patch panel y PDU anotables. |
| <img src="docs/screenshots/topologia.png" alt="Topología automática"> | **Esquemas de red** · diagramas con iconos y **topología automática**: catlan lee LLDP, CDP y la tabla MAC de un switch y dibuja qué hay en cada puerto. **En vivo**, con el estado y el tráfico de cada conexión. |

### Conocimiento y ajustes

| | |
|---|---|
| <img src="docs/screenshots/wiki-guia.png" alt="Wiki"> | **Wiki** · procedimientos en Markdown con editor visual e imágenes. `[[#id]]` enlaza un equipo, `[[INC-n]]` una incidencia y `[[Página]]` otra página. Las páginas marcadas para autoayuda las **sugiere Kitty** al usuario. Con pasos `- [ ] paso`, una página es un **procedimiento** que se ejecuta y guarda quién hizo cada paso y cuándo. Trae la **Guía de catlan**, que se pone al día sola mientras no la edites. |
| | **Actividad** · quién cambió qué, con una foto de cada versión y **deshacer** (`Ctrl+Z`) al borrar. |
| | **Cumplimiento** · informe **ENS, RGPD y NIS2** con sus artículos: inventario, parches y Windows sin soporte, antivirus, BitLocker, firewall, copias, 2FA, accesos remotos y a contraseñas, incidencias y garantías. Se imprime o se guarda en PDF. |
| <img src="docs/screenshots/buscador.png" alt="Buscador"> | **Buscador** (`Alt+C` o `/`) · busca en todo; `W:` wiki, `U:` equipos, `T:` incidencias y `L:` **dónde está una MAC o IP**. |
| <img src="docs/screenshots/opciones.png" alt="Administración"> | **Administración** · usuarios y grupos (edición o solo vista), login con el dominio, avisos con prueba, página de estado, copias de seguridad, actualizaciones y el estado de catlan en **Sistema**. En **Automatización**: el gestor de contraseñas, **reglas «si pasa X, haz Y»** (caída o disco lleno → incidencia o tarea) y **webhooks de entrada** para Veeam, Synology o scripts. En **Mi cuenta**: foto de perfil, verificación en dos pasos, tema y ayuda. |

Además: **dashboard** personalizable (arrastrar, agrandar, líneas, barras o tarta) con la **nota de salud de la red**, **tutorial** guiado, aviso si dos
personas editan lo mismo a la vez, tema claro y oscuro, y la web se adapta al móvil.

<p align="center">
  <img src="docs/screenshots/dashboard-claro.png" width="64%" alt="Tema claro">
  &nbsp;
  <img src="docs/screenshots/movil.png" width="22%" alt="En el móvil">
</p>

## Arranque rápido

Con Docker:

```bash
git clone https://github.com/TRristan/catlan.git
cd catlan
docker compose up -d
```

Para no compilar, usa la imagen publicada `ghcr.io/trristan/catlan:latest` (en `docker-compose.yml`, cambia `build: .`
por `image:`), o baja el ejecutable de [Releases](https://github.com/TRristan/catlan/releases) para Linux o Windows.

O compílalo con Rust 1.85 o más nuevo ([rustup.rs](https://rustup.rs)):

```bash
cargo build --release              # el servidor: target/release/catlan (en Windows, catlan.exe)
cargo build --release -p kitty     # solo en Windows: kitty.exe, el programa de los PCs
./target/release/catlan
```

El ejecutable no necesita nada más: cópialo donde quieras, con `kitty.exe` al lado si lo usas. Los datos van a `data/`,
junto a él.

Abre **https://localhost:8080**, acepta el certificado (catlan escribe su huella al arrancar) y entra con
**admin / admin**: te pide cambiar la contraseña antes de nada.

¿Contraseña olvidada? Un administrador te pone una en **Administración → Usuarios y grupos**. Si eres el único, en el
servidor (sin parar catlan):

```bash
catlan restablecer admin          # o: docker compose exec catlan catlan restablecer admin
```

Saca una contraseña provisional, quita la verificación en dos pasos de ese usuario y cierra sus sesiones.

## Los primeros 10 minutos

<img src="docs/screenshots/tutorial.png" alt="Tutorial guiado" width="100%">

1. **Al entrar**, un tutorial te enseña cada grupo de la barra (se repite en **Mi cuenta → Ayuda**). La **Guía de
   catlan**, en Conocimiento, tiene el detalle.
2. **Tu equipo**: en **Administración → Usuarios y grupos** pega una lista de nombres y reparte grupos de *edición* o
   de *solo vista*. O conecta tu dominio ([cómo](#usuarios-del-dominio-ldap-y-oidc)).
3. **Avisos**: en **Administración → General**, tu correo, un bot de Telegram o un webhook, y «Enviar aviso de prueba».
4. **Inventario → Descubrir red** con tu red (por ejemplo `10.0.0.0/24`) y añade lo que encuentre.
5. **Monitor**: «Vigilar» lo que no puede caerse.
6. **Hardware → Añadir equipo** con la IP y la comunidad SNMP de tu NAS, switch, SAI o impresora. Desde un switch,
   **Dibujar topología**.
7. **PCs (Kitty)**: en **Inventario → Añadir con Kitty** descarga `kitty.exe` en el PC, ábrelo, pulsa **Conectar este
   PC** y acéptalo cuando pida entrar.

## Kitty: el gato de catlan en cada PC

<p align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/logo/kitty/kit/kitty-horizontal-dark.svg">
  <img src="docs/logo/kitty/kit/kitty-horizontal.svg" width="240" alt="Kitty">
</picture>
</p>

**Kitty** es un solo `kitty.exe` (Rust, sin PowerShell) que sirve el propio catlan en **Inventario → Añadir con
Kitty**. Se abre, **Conectar este PC** busca catlan en la red y se instala en `Archivos de programa\Kitty` como
**servicio de Windows** (arranca con el PC y Windows lo levanta si se cae), anclado al certificado de catlan. Para muchos
PCs (GPO, RMM, un .bat), como administrador: `kitty.exe instalar https://catlan:8080 HUELLA` (la línea exacta, con la
huella, sale en ese mismo diálogo). Un administrador acepta cada PC; hasta entonces no envía nada ni deja abrir
incidencias.

**Para IT**
- **Estado cada 15 s**: nombre, sistema, modelo, CPU, memoria, discos, IPs, tiempo encendido y nº de serie. Cada 5
  minutos, los errores y críticos del **Visor de eventos** (con las rutas de usuario tapadas); un crítico avisa.
- **Parches** (último, pendientes, reinicio pendiente; aviso a los 30 días sin parchear) y **semáforo de seguridad**.
- **Programas**: instala y actualiza los que elijas con winget y, si lo activas, cuenta lo instalado (se busca con Alt+C).
- **Control remoto** por WebSocket (pantalla principal, ratón, teclado y archivos de hasta 20 MB), **scripts** de
  PowerShell como SYSTEM y **Wake-on-LAN**.
- **Se actualiza solo** con el `kitty.exe` que reparte catlan, comprobando su sha256.

**Para el usuario**
- Un **gato en la bandeja**: «¿Qué está fallando?» abre una incidencia, con captura si quiere, y sugiere páginas de la
  wiki mientras escribe.
- **Mis avisos**: el estado de sus incidencias y un **chat** con IT. Los **avisos** de IT («el correo estará caído de
  14 a 15 h») abren la ventana solos.
- El control remoto **siempre pregunta** («¿Permitir?», se rechaza solo a los 60 s) y una barra con botón de **cortar**
  avisa mientras dura.
- Kitty no envía usuarios, procesos ni archivos. Solo un administrador de catlan puede cerrarlo.

En **Linux**, `curl … /kitty.sh | sudo sh` (misma ventana) envía el estado y el journal cada 5 minutos, sin ventana ni
control remoto. Para quitarlo: `sudo sh /usr/local/lib/kitty-agent.sh quitar`.

<details>
<summary>Quitar Kitty de un PC con Windows</summary>

En una consola como administrador:

```
"%ProgramFiles%\Kitty\kitty.exe" desinstalar
```
</details>

catlan reparte `kitty.exe` si está **junto a su ejecutable** o en su carpeta de datos (en Docker, en `/data`).

## Tus datos y seguridad

- Todo vive en **`data/catlan.db`** (SQLite, modo WAL) en tu servidor. catlan **solo se conecta** a lo que le pidas
  vigilar o leer y a tus canales de aviso.
- **HTTPS siempre**: sin `CATLAN_CERT`, crea un certificado en `data/tls.pem` y escribe su huella al arrancar y en
  **Administración → Sistema**. El comando de Kitty lleva esa huella, así nadie en la red puede hacerse pasar por catlan.
- Contraseñas con PBKDF2-SHA256 (600 000 iteraciones), límite de intentos por IP y por usuario y **verificación en dos
  pasos** (TOTP).
- Las credenciales de SNMP, SSH y avisos nunca salen por la web; la copia que se descarga **va cifrada** con una
  contraseña.
- El **gestor de contraseñas** cifra con la clave `data/vault.key`, que no está en la base de datos: una copia de la
  base de datos sola no descubre ninguna. Solo se usa con 2FA, y la URL de los webhooks se guarda como hash.

Qué protege catlan, qué no y cómo avisar de un fallo de seguridad: [SECURITY.md](SECURITY.md).

## Usuarios del dominio (LDAP y OIDC)

En **Administración → General → Inicio de sesión con el dominio**:

- **Active Directory**, solo por **LDAPS**: servidor (`ldaps://dc1.empresa.local`) y dominio. catlan hace el bind con
  el propio usuario (`juan`, `juan@empresa.local` o `EMPRESA\juan`) y lee sus grupos; no hace falta cuenta de servicio.
  Si el certificado del controlador no es de una CA conocida, pega su huella SHA-256.
- **OIDC** (Entra ID, Google Workspace, Keycloak…): emisor, id y secreto del cliente; la dirección de vuelta es la que
  enseña catlan (`…/api/sso/callback`). Flujo de código con PKCE. En Entra, activa el «groups claim»; Google no manda
  grupos y su dominio de correo cuenta como el grupo `@empresa.com`.
- **Grupos con acceso**, uno por línea: `grupo del dominio | grupo de catlan` o `grupo del dominio | admin`. Quien no
  está en ninguno no entra.
- **Los usuarios locales siguen entrando siempre**, `admin` incluido, aunque el dominio no conteste. Las sesiones del
  dominio duran 12 horas.

## Actualizar catlan

> [!WARNING]
> Antes de actualizar, haz una copia de `data/` (catlan también guarda una antes de tocar la base de datos).

En **Administración → Sistema → Actualizaciones**: **Buscar actualizaciones** mira
[Releases](https://github.com/TRristan/catlan/releases), **Actualizar ahora** descarga, comprueba el sha256 y reinicia,
y **Actualizar solo** lo hace una vez al día. catlan solo se conecta a GitHub si se lo pides. En Docker, actualiza la
imagen. Con systemd, pon `Restart=on-failure`.

Lo que obliga a hacer algo a mano sube el primer número de la versión y viene en el [CHANGELOG](CHANGELOG.md). Al
pasar a la 2.0, por ejemplo, hay que reinstalar Kitty en los PCs (mismo comando).

<details>
<summary>Vienes de la versión 1.0 en Python</summary>

Misma base de datos, usuarios, contraseñas, copias cifradas, web y API. Para catlan, copia `data/`, pon el ejecutable
`catlan` en la carpeta donde estaba `catlan.py` (o indica la carpeta con `CATLAN_DATA`) y arráncalo: aplica las
migraciones que falten y guarda antes una copia. `python catlan.py restablecer` pasa a ser `catlan restablecer`, y
`descifrar` igual. Vuelve a pegar la línea de Kitty en cada PC para pasar al programa nuevo; conserva la ficha.
</details>

## Configuración

Todo se configura desde la web. Opcionalmente, con variables de entorno:

| Variable | Por defecto | Qué hace |
|---|---|---|
| `CATLAN_PORT` | `8080` | Puerto (HTTPS y HTTP en el mismo) |
| `CATLAN_DATA` | `data/` junto al ejecutable | Carpeta de la base de datos |
| `CATLAN_PASSWORD` | (vacío) | Contraseña inicial de `admin`. Vacía: `admin`, a cambiar al entrar |
| `CATLAN_CERT` · `CATLAN_KEY` | (vacío) | Certificado y clave propios (PEM). Vacío: autofirmado en `data/tls.pem` |
| `CATLAN_PROXIES` | `127.0.0.1,::1` | Proxies de confianza para `X-Forwarded-For` y `X-Forwarded-Proto` |
| `CATLAN_SYSLOG_PORT` | `514` | UDP del syslog (`0`: apagado; en Linux, 514 necesita root o `CAP_NET_BIND_SERVICE`) |
| `CATLAN_FLOW_PORT` | `0` | UDP de NetFlow, IPFIX y sFlow (lo típico: `2055` o `6343`; `0`: apagado). Solo acepta IPs de equipos de Hardware |
| `CATLAN_SMTP_HOST` · `_PORT` · `_USER` · `_PASS` | (vacío) · `587` | Correo de avisos (465 = SSL directo). Lo de **Administración → General** manda sobre esto |
| `CATLAN_MAIL_FROM` · `CATLAN_MAIL_TO` | (vacío) | Remitente y destinatarios (separados por comas) |
| `CATLAN_TELEGRAM_TOKEN` · `CATLAN_TELEGRAM_CHAT` | (vacío) | Avisos por Telegram |
| `CATLAN_WEBHOOK_URL` | (vacío) | Slack, Teams, Discord, Mattermost o Google Chat |

## Copias de seguridad

- **Una al día**, sola, en `data/backups/` (guarda las 7 últimas; se ven en **Administración → Sistema**).
- **Administración → Descargar copia de seguridad** baja toda la base de datos cifrada con la contraseña que elijas
  (`.catlan`). Para restaurarla, con catlan parado:

```bash
catlan descifrar catlan-20261120-1800.catlan data/catlan.db
```

> [!IMPORTANT]
> Si usas el **gestor de contraseñas**, guarda también `data/vault.key` (aparte, en un sitio seguro). Sin ese archivo,
> una copia restaurada no puede abrir las contraseñas guardadas.

Al arrancar, catlan comprueba la base de datos, aplica las migraciones que falten (con copia antes) y se niega a abrir
una de una versión más nueva.

## Pruébalo en tu hardware

No tengo un armario lleno de Cisco, MikroTik, SAIs e impresoras, y tú a lo mejor sí. Lo que más ayuda ahora mismo:

1. Arranca catlan (`docker compose up -d`; nada sale de tu red) y apúntalo a lo que tengas: **Hardware → Añadir
   equipo**, **Dibujar topología** en un switch, la copia de configuraciones por SSH, NetFlow o sFlow de tu router, tu
   AD por LDAPS o Kitty en un PC.
2. Abre un [informe de prueba en hardware](https://github.com/TRristan/catlan/issues/new?template=prueba-hardware.yml):
   un formulario corto con el modelo, el firmware y qué pasó. **Un «funciona» también sirve**: así sé qué está probado.
3. Si encuentras un fallo, sales en el [muro de la fama](HALL_OF_FAME.md) con tu nombre, tu equipo y lo que encontraste.

Lo más buscado, porque solo está probado con simuladores: switches **Cisco, HP/Aruba, Ubiquiti y MikroTik** (SNMP,
LLDP/CDP y SSH), **SAIs** con tarjeta de red, **impresoras** de red, grabadores **Hikvision**, exportadores **NetFlow,
IPFIX y sFlow**, y **Active Directory** o **Entra ID** reales. Un fallo de seguridad, en privado: [SECURITY.md](SECURITY.md).

## Estado y límites conocidos

- **Sin probar con hardware real**: los perfiles SNMP de Cisco, HP/Aruba, Ubiquiti, MikroTik, SAI, impresoras y
  Hikvision, la topología automática (probada con snmpsim), la copia por SSH (servidor simulado), NetFlow/IPFIX/sFlow
  (paquetes hechos a mano; de v9/IPFIX no se lee el muestreo) y el dominio (AD y OIDC de mentira).
- Dominio: solo grupos directos de AD (sin anidados), solo LDAPS, y en Entra con más de 200 grupos el id_token no los trae.
- La ventana de Kitty y el control remoto son **solo para Windows**, y el remoto ve solo la pantalla principal.
- Los programas de Kitty son el mismo conjunto para todos los PCs (no por grupos) y solo los que están en winget.
- Un usuario puede terminar `kitty.exe` desde el Administrador de tareas; el envío del estado sigue (lo hace el
  servicio de SYSTEM) y la ventana vuelve en el siguiente inicio de sesión.
- La SAI solo por SNMP: los que solo hablan NUT, no por ahora.
- La imagen de Docker no incluye `kitty.exe`: cópialo a `/data`.
- Los webhooks de entrada solo por HTTPS: si la herramienta no acepta el certificado autofirmado de catlan, dale uno
  propio (`CATLAN_CERT`) o pon catlan detrás de un proxy. Probados con peticiones simuladas, no con Veeam ni Synology.
- El informe de Cumplimiento recoge lo técnico que catlan ve; no sustituye a la auditoría ni a las medidas organizativas.
- La API no está documentada (sin OpenAPI) y puede cambiar.

## Rendimiento

Con `python tests/carga.py <equipos> <segundos>`: Kitty de mentira enviando su estado por HTTPS cada 15 s, en un PC de
16 hilos con Windows 11, cliente y catlan en la misma máquina, 90 s por prueba:

| Equipos con Kitty | Envíos/s | Errores | Latencia mediana · p99 | CPU de catlan (100 % = un núcleo) | Memoria |
|---|---|---|---|---|---|
| 500 | 33 | 0 | 5 ms · 29 ms | 7 % (máx. 11 %) | 15 MB |
| 1.000 | 67 | 0 | 5 ms · 30 ms | 15 % (máx. 24 %) | 17 MB |
| 3.000 | 200 | 0 | 7 ms · 32 ms | 54 % (máx. 64 %) | 19 MB |

No incluye el monitor ni a los técnicos usando la web, y no está medido en máquinas pequeñas (Raspberry Pi, VM de 1
vCPU): repítela en tu hardware antes de pasar de unos cientos de equipos. El historial de métricas se borra a los 7
días y las medias por hora a los 400; se cambia en **Administración → Sistema → Cuánto se guarda**.

## Desarrollo

```text
src/          el servidor (Rust: tokio + hyper + axum)
  web/          la API: una tabla de rutas por área, con el permiso de cada una
  monitor.rs    comprobaciones, avisos, SLA, syslog, IPAM y equipos nuevos
  snmp.rs       SNMP v2c y v3 (BER a mano, firma y cifrado USM)
  health.rs     perfiles por fabricante (SAI, impresoras…), interfaces, topología y Kitty
  flows.rs      colector de NetFlow v5/v9, IPFIX y sFlow v5
  configs.rs    copia de configuraciones por SSH, con versiones y diff
  sso.rs        LDAPS y OIDC
  remote.rs     el relevo del control remoto
  ui/           la web (HTML, CSS y JS sin dependencias); build.rs la une en una página dentro del ejecutable
kitty/        Kitty (kitty.exe, se instala solo) y el instalador de Linux (kitty.sh)
tests/        tests de la API contra el ejecutable (Python) y de la web en un navegador (Playwright)
docs/         capturas y el logo de catlan y de Kitty
```

```bash
cargo test                           # lo interno: BER, AES y USM (vectores oficiales), TOTP, copias cifradas, SLA…
cargo build --release
python tests/test_catlan.py          # API completa contra el ejecutable (SMTP, webhook y SNMP de mentira)
pip install snmpsim pysmi cryptography
python tests/test_snmpv3.py          # SNMPv3 contra snmpsim, en las 7 combinaciones de firma y cifrado
python tests/test_topologia.py       # topología automática (LLDP, CDP, MAC, ARP) contra snmpsim
python tests/carga.py 1000 90        # carga: 1.000 Kitty cada 15 s durante 90 s
python tests/capturas.py             # rehace docs/screenshots con una empresa inventada (Playwright + snmpsim)
```

GitHub Actions compila y pasa todo en cada cambio (el servidor en Linux, Kitty en Windows). Para publicar una versión:
sube la versión en `Cargo.toml` y crea la etiqueta (`git tag vX.Y.Z && git push --tags`); Actions publica los
ejecutables con su `SHA256SUMS`.

## Licencia

[GPL-3.0](LICENSE): puedes usarlo, estudiarlo, modificarlo y compartirlo; si distribuyes una versión modificada, tiene
que ser también GPL-3.0 y con su código.
