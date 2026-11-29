*catlan es la web de sistemas e inventario de tu equipo de IT: wiki, inventario, esquemas, racks, monitor, salud, incidencias y dashboard, todo enlazado entre sí.* Esta página la creó catlan al instalarse: es tuya, edítala o bórrala cuando quieras.

## Primeros pasos
1. Cambia la contraseña de **admin** (te la pide al entrar) y da de alta a tu equipo en **Administración → Usuarios y grupos**.
2. Configura los avisos (correo, Telegram o un webhook de Slack, Teams o Discord) en **Administración → General** y pulsa «Enviar aviso de prueba».
3. Mete tus equipos en **Inventario**: uno a uno, **En serie** o con **Descubrir red**.
4. Vigila lo que no puede caerse en **Monitor**: ping, puertos, webs, certificados y DNS.
5. Lee temperaturas, discos, ventiladores y puertos de NAS y switches en **Hardware** (por SNMP).
6. ¿Te pierdes? **Mi cuenta → Ver el tutorial** lo repite cuando quieras.

## Qué hace cada sección
- **Dashboard**: tu tablero. En «Personalizar» eliges las tarjetas, las arrastras y las agrandas.
- **Wiki**: procedimientos y documentación en Markdown, con editor visual. Enlaza un equipo con `[[#id]]`, una incidencia con `[[INC-n]]` (sale en su ficha, en «Enlazada desde») y otra página con `[[Nombre de la página]]`.
- **Inventario**: cada equipo con su IP, nº de serie, ubicación, estado, fin de garantía y notas. Filtra, exporta a CSV y, desde la ficha, copia la IP, haz ping o abre su web. Las garantías que caducan salen arriba y avisan 30 días antes; en **Caducidades**, lo mismo para licencias, dominios, certificados y contratos. Si un equipo envía su **syslog** a catlan (UDP 514), sale en su ficha y en **Syslog**.
- **Esquemas**: diagramas de red con iconos y conexiones. **Topología automática** lo dibuja solo leyendo LLDP, CDP y la tabla MAC de un switch. En vivo, una conexión se pone roja si cae su puerto o su equipo, y más gruesa cuanto más tráfico lleva.
- **Racks**: armarios montados U a U, con bocas de switch, patch panel y PDU.
- **Redes**: tus subredes con las IPs libres y en uso, y los conflictos: una IP en dos equipos del inventario o un equipo que responde sin estar en él. Cada hora barre tus redes (hasta /22) y avisa una vez de cada equipo nuevo; en **Equipos nuevos** lo das de alta o lo ignoras.
- **Monitor**: comprueba cada pocos segundos lo que elijas y avisa en pantalla, con el sonido de cada dispositivo y por tus canales. Si cae un switch, avisa de él y no de todo lo que cuelga de él.
- **Hardware**: SNMP v2c y v3 (Synology, QNAP, Cisco, HP, Ubiquiti, MikroTik…) y grabadores Hikvision, con gráficos de hasta 90 días. En **Interfaces**, el tráfico de cada puerto; avisa si uno pasa del 90 % de su velocidad 5 minutos seguidos o si acumula errores. En switches y routers Cisco, HP y MikroTik, con un usuario SSH, catlan guarda además su **configuración** cada día y te enseña qué cambió.
- **Hardware**: SNMP v2c y v3 (Synology, QNAP, Cisco, HP, Ubiquiti, MikroTik…) y grabadores Hikvision, con gráficos de hasta 90 días. En switches y routers Cisco, HP y MikroTik, con un usuario SSH, catlan guarda además su **configuración** cada día y te enseña qué cambió. Un **SAI** con SNMP (tipo «SAI (UPS-MIB)») enseña su batería, autonomía y carga, y avisa si se va la luz, si la batería está baja y cuando vuelve la luz.
- **Hardware**: SNMP v2c y v3 (Synology, QNAP, Cisco, HP, Ubiquiti, MikroTik…) y grabadores Hikvision, con gráficos de hasta 90 días. Con el tipo **Impresora**, el tóner y el papel que quedan, y un aviso al bajar del 10 %. En switches y routers Cisco, HP y MikroTik, con un usuario SSH, catlan guarda además su **configuración** cada día y te enseña qué cambió.
- **PCs (Kitty)**: los PCs con Kitty, su control remoto, los que piden entrar y los programas que IT instala en todos.
- **Tráfico**: quién gasta el ancho de banda, por IP y por aplicación, con el NetFlow, IPFIX o sFlow de tus routers y switches. Se activa en el servidor (`CATLAN_FLOW_PORT`, p. ej. 2055) y solo acepta lo que llega de la IP de un equipo de Hardware.
- **Monitor → Mantenimientos**: todo lo silenciado o con un mantenimiento programado, en una lista.
- **Incidencias**: tickets con prioridad, estado, persona o grupo asignado, seguimiento e incidencias hijas. En **Mis tareas**, tu tablero con tus incidencias, tareas y notas.
- **Página de estado** (`/estado`, sin login): para tus usuarios, verde, ámbar o rojo de los servicios del Monitor que elija un administrador en **Administración**, con el nombre que les dé, y el título de las incidencias abiertas marcadas «Publicar el título en la página de estado». Viene apagada.
- **Actividad**: quién cambió qué y cuándo, con una foto de cada versión.
- **Administración** (administradores): avisos, inicio de sesión con el dominio, copia de seguridad y zona de peligro; **Usuarios y grupos**; y **Sistema** (base de datos, copias diarias, estado del monitor).
- **Mi cuenta**: tema, color y densidad de este navegador, tu contraseña y la verificación en dos pasos.

## Trucos
- **Alt+C** o **/** abre el buscador: busca en todo. Empieza por `W:` para la wiki, `U:` para equipos y `T:` para incidencias.
  Con `L:` y una MAC o una IP, e Intro, dice en qué switch, puerto y rack está ese equipo (lo lee de la tabla MAC de
  los switches de Hardware; primero, el puerto de acceso).
- **Silenciar** un dispositivo, o **Mantenimiento** para todos, evita avisos mientras trabajas.
- Si dos personas editan lo mismo, catlan avisa en vez de pisar los cambios del otro.
- ¿Contraseña olvidada? Un administrador te pone una nueva en Administración → Usuarios y grupos. Si eres el único administrador, en el servidor: `catlan restablecer tu-usuario`.
- ¿Borraste algo sin querer? **Ctrl+Z** (o «Deshacer» en el aviso) en los 10 segundos siguientes; después, en Actividad sigue la foto de lo borrado.
- En el inventario, marca varios equipos para **cambiarles** la ubicación o el estado de una vez, o programarles un **mantenimiento** (también desde un rack: menú ⋯).
- Kitty en Windows y Linux: **Inventario → Añadir con Kitty** da una línea para pegar en PowerShell o en la terminal. En Windows deja un gato en la bandeja para que cada usuario avise a IT: sus avisos llegan como incidencias de su equipo.

## Tus datos: todo se queda en tu servidor
- catlan funciona entero en la máquina donde lo instalas, con una base de datos SQLite en `data/catlan.db`. Sin nube, sin cuentas externas, sin analítica, sin telemetría y sin publicidad.
- La web no carga nada de Internet: ni fuentes, ni scripts, ni imágenes de terceros.
- catlan solo se conecta a:
  - los equipos y direcciones que tú le pidas vigilar o leer (ping, puertos, webs, certificados, DNS, SNMP, Hikvision) y las redes que le pidas descubrir o escanear, y las de **Redes**, que barre con ping cada hora;
- catlan escucha syslog en UDP 514 (`CATLAN_SYSLOG_PORT`) y solo guarda lo que llega de IPs del inventario, 30 días.
- Si lo activas (`CATLAN_FLOW_PORT`), escucha NetFlow/sFlow y guarda 7 días de quién habla con quién y cuánto (IPs, puertos y bytes, sin contenido), solo de los equipos de Hardware.
  - los canales de aviso que configures: tu servidor de correo, la API de Telegram (`api.telegram.org`) si pones un bot, y tu webhook.
- Kitty solo envía nombre del equipo, sistema, modelo, CPU, memoria, discos, IPs, tiempo encendido, nº de serie y los errores y críticos del Visor de eventos o del journal de Linux (con las rutas de usuario tapadas), más los avisos que escriba el usuario en su ventana, y solo después de que un administrador lo acepte. Nada de usuarios, programas, archivos ni lo que se hace en el equipo.
- Las contraseñas de los usuarios se guardan con PBKDF2: no se pueden leer. Las de SNMP, correo y Telegram se guardan en la base de datos y nunca salen por la web. La copia de seguridad las incluye, por eso **va cifrada con la contraseña que elijas**: sin ella no se puede abrir.
- Verificación en dos pasos: menú de tu usuario → «Verificación en dos pasos», con cualquier app de autenticación.
- Lo que borras queda en Actividad hasta que borras la base de datos (Administración → zona de peligro, con contraseña y copia previa).

## Qué no hace
- No es un antivirus ni un EDR: no vigila lo que hacen los usuarios ni controla los equipos a distancia.
- No hace copias de tus servidores: solo de su propia base de datos (**Administración → Descargar copia de seguridad**).
- No envía nada a nadie que no hayas configurado tú.
- No necesita Internet para funcionar.
- HTTPS siempre: con tu certificado (`CATLAN_CERT` y `CATLAN_KEY`) o con uno autofirmado que catlan crea al arrancar; su huella está en Administración → Sistema. Detrás de un proxy, pon su IP en `CATLAN_PROXIES`.
