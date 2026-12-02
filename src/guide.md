*catlan es la web de sistemas e inventario de tu equipo de IT: wiki, inventario, esquemas, racks, monitor, hardware, PCs con Kitty, incidencias, contraseñas y dashboard, todo enlazado entre sí.* Esta página la creó catlan al instalarse y se pone al día sola con cada versión mientras nadie la edite; si la editas, pasa a ser tuya.

## Primeros pasos
1. Cambia la contraseña de **admin** (te la pide al entrar) y activa la **verificación en dos pasos** en **Mi cuenta**.
2. Da de alta a tu equipo en **Administración → Usuarios y grupos** (o conecta el dominio en **Administración → General**).
3. Configura los avisos (correo, Telegram o un webhook de Slack, Teams o Discord) en **Administración → General** y pulsa «Enviar aviso de prueba».
4. Mete tus equipos en **Inventario**: uno a uno, **En serie**, con **Descubrir red** o con **Kitty** en cada PC.
5. Vigila lo que no puede caerse en **Monitor** y lee el hardware de NAS, switches y SAI en **Hardware**.
6. ¿Te pierdes? **Mi cuenta → Ver el tutorial** lo repite cuando quieras.

## Qué hace cada sección
- **Dashboard**: tu tablero. En «Personalizar» eliges las tarjetas, las arrastras y las agrandas. La tarjeta **Nota de salud de la red** da una nota de 0 a 100 (parches, garantías, discos, copias y equipos vigilados) y dice qué la subiría más.
- **Monitor**: ping, puertos, webs, certificados y DNS cada pocos segundos, con aviso en pantalla, sonido y por tus canales. Si cae un switch, avisa de él y no de todo lo que cuelga de él. **Disponibilidad** da el % de cada mes y **Mantenimientos** lo silenciado.
- **Hardware**: SNMP v2c y v3 (Synology, QNAP, Cisco, HP, Ubiquiti, MikroTik…), SAI, impresoras (tóner y papel) y grabadores Hikvision, con gráficos de hasta 90 días y el tráfico de cada puerto. En switches Cisco, HP y MikroTik, con un usuario SSH, catlan guarda su **configuración** cada día y enseña qué cambió.
- **Syslog**: lo que mandan tus equipos por UDP 514; también sale en la ficha de cada uno.
- **Tráfico**: quién gasta el ancho de banda, con el NetFlow, IPFIX o sFlow de tus routers (se activa con `CATLAN_FLOW_PORT`).
- **Caducidades**: licencias, dominios, certificados y contratos; avisan 30 días antes, igual que las garantías del inventario.
- **Incidencias**: con prioridad, estado, persona o grupo, seguimiento e incidencias hijas. **Mis tareas** es tu tablero personal.
- **PCs (Kitty)**: los PCs con Kitty, su sistema, discos, parches y seguridad (antivirus, BitLocker, firewall), el **control remoto** (siempre con permiso de quien usa el PC), **Avisos** en su ventana, **Scripts** y los **Programas** que IT instala en todos.
- **Inventario**: cada equipo con IP, nº de serie, ubicación, estado, garantía y notas; su ficha junta su historial, incidencias, syslog, credenciales y todo lo que lo enlaza. Exporta a CSV y cambia muchos a la vez.
- **Contraseñas**: las credenciales del equipo de IT (switches, NAS, iDRAC…), cifradas y ligadas a la ficha de su equipo, y si quieres solo para un grupo. **Solo con verificación en dos pasos**: un administrador con 2FA lo activa en **Administración → Automatización**, y sin 2FA no se ve nada. Cada vez que alguien ve una contraseña escribe el código de su app y queda apuntado en Actividad.
- **Redes (IPAM)**: tus subredes con las IPs libres y en uso y los conflictos; cada hora busca equipos nuevos y avisa una vez de cada uno.
- **Racks** (U a U, con bocas de switch y patch panel) y **Esquemas de red** (a mano o dibujados solos leyendo LLDP, CDP y la tabla MAC; en vivo se ponen rojos si cae un puerto).
- **Wiki**: documentación en Markdown con editor visual. Enlaza un equipo con `[[#id]]`, una incidencia con `[[INC-n]]` y otra página con `[[Nombre]]`. Escribe los pasos como `- [ ] paso` y la página se convierte en un **procedimiento**: «Ejecutar procedimiento» guarda quién marcó cada paso y cuándo (altas, bajas, cambio de tóner…).
- **Actividad**: quién cambió qué y cuándo, con una foto de cada versión.
- **Cumplimiento**: un informe para auditorías **ENS, RGPD y NIS2**, listo para imprimir o guardar en PDF, con lo que catlan ya sabe: inventario, parches y Windows sin soporte, antivirus, cifrado, firewall, copias, 2FA, accesos remotos y a contraseñas, incidencias y garantías.
- **Administración** (administradores): avisos, dominio, página de estado, copia de seguridad; **Usuarios y grupos**; **Automatización** (gestor de contraseñas, reglas y webhooks) y **Sistema**.
- **Página de estado** (`/estado`, sin login): verde, ámbar o rojo de los servicios que elijas, para tus usuarios. Viene apagada.

## Automatización
- **Reglas «si pasa X, haz Y»** (Administración → Automatización): si cae un equipo, o un disco pasa del umbral, abre una incidencia (con su prioridad, persona o grupo) o crea una tarea en el tablero de alguien. No repite mientras la anterior siga abierta.
- **Webhooks de entrada**: genera una URL y pégala en Veeam, Synology (Hyper Backup, Active Backup) o en cualquier script. Manda un POST con JSON como `{"source": "veeam", "title": "Copia diaria", "status": "Failed", "host": "192.168.1.10"}`. Si va mal se abre una incidencia; si va bien queda como evento, y las copias cuentan en Cumplimiento y en la nota de la red.

## Trucos
- **Alt+C** o **/** abre el buscador: busca en todo (también los nombres de las credenciales, nunca las contraseñas). Empieza por `W:` para la wiki, `U:` para equipos y `T:` para incidencias; con `L:` y una MAC o una IP, e Intro, dice en qué switch, puerto y rack está.
- **Nuevo** (arriba) crea cualquier cosa, en el mismo orden que la barra lateral.
- **Silenciar** un dispositivo, o **Mantenimiento** para varios, evita avisos mientras trabajas.
- Si dos personas editan lo mismo, catlan avisa en vez de pisar los cambios del otro.
- ¿Borraste algo sin querer? **Ctrl+Z** (o «Deshacer» en el aviso) en los 10 segundos siguientes; después, en Actividad sigue la foto de lo borrado.
- ¿Contraseña olvidada? Un administrador te pone una nueva en Usuarios y grupos. Si eres el único administrador, en el servidor: `catlan restablecer tu-usuario`.
- **Kitty**: en **Inventario → Añadir con Kitty** tienes el enlace a `kitty.exe` y la línea para instalarlo en muchos PCs (`kitty.exe instalar …` como administrador). Es un servicio de Windows que arranca con el PC; deja un gato en la bandeja para que cada usuario avise a IT, y sus avisos llegan como incidencias de su equipo. En Linux, la línea de `kitty.sh`.

## Tus datos: todo se queda en tu servidor
- catlan funciona entero en la máquina donde lo instalas, con una base de datos SQLite en `data/catlan.db`. Sin nube, sin cuentas externas, sin analítica ni telemetría. La web no carga nada de Internet.
- catlan solo se conecta a:
  - los equipos y redes que tú le pidas vigilar, leer, descubrir o barrer;
  - los canales de aviso que configures (tu correo, `api.telegram.org` si pones un bot, tu webhook);
  - GitHub, para buscar versiones nuevas, solo cuando pulsas «Buscar» o activas «Actualizar solo» (Administración → Sistema).
- Escucha syslog (UDP 514, solo de IPs del inventario, 30 días), los webhooks que configures y, si lo activas, NetFlow/sFlow (7 días, sin contenido).
- **Kitty** solo habla con catlan, y solo después de que un administrador lo acepte. Envía nombre, sistema, modelo, CPU, memoria, discos, IPs, nº de serie, tiempo encendido, parches, antivirus, BitLocker y firewall, y los errores del Visor de eventos (con las rutas de usuario tapadas); la lista de programas, solo si la activas. Nada de archivos, navegación ni lo que hace el usuario. El control remoto pide permiso a quien usa el PC cada vez y queda en el historial del equipo.
- Las contraseñas de los usuarios se guardan con PBKDF2 y no se pueden leer. Las de SNMP, SSH y avisos se guardan en la base de datos y nunca salen por la web. Las del **gestor de contraseñas** van cifradas con la clave `data/vault.key`, que está fuera de la base de datos: **guárdala aparte**, porque sin ella una copia restaurada no las abre.
- La copia de seguridad (Administración → General) va **cifrada con la contraseña que elijas**. Además, catlan guarda una copia diaria en `data/backups/` (las 7 últimas).
- HTTPS siempre: con tu certificado (`CATLAN_CERT` y `CATLAN_KEY`) o con uno autofirmado que catlan crea al arrancar; su huella está en Administración → Sistema. Detrás de un proxy, pon su IP en `CATLAN_PROXIES`.

## Qué no hace
- No es un antivirus ni un EDR: no vigila lo que hacen los usuarios.
- No hace copias de tus servidores: solo de su propia base de datos. Las de Veeam o Synology las vigila por webhook.
- No sustituye a una auditoría: el informe de Cumplimiento recoge lo técnico, y las medidas organizativas (políticas, formación, contratos) las pones tú.
- No envía nada a nadie que no hayas configurado tú, y no necesita Internet para funcionar.
