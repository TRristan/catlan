# Cambios

Cada versión, lo que cambia para quien usa catlan. Sigue [SemVer](https://semver.org/lang/es/): el primer número sube
cuando hay que hacer algo a mano al actualizar.

## 2.4.1

### Cambia
- La **Guía de catlan** de la wiki se pone al día sola con cada versión mientras nadie la haya editado; ahora cuenta
  todo lo de la 2.4 y corrige lo que estaba desfasado (cómo se instala Kitty, qué envía, dónde está la 2FA).
- **Alt+C** encuentra también las credenciales del gestor (nombre, equipo y usuario; nunca la contraseña) y **Nuevo**
  tiene **Contraseña…**.
- En la wiki, los pasos `- [ ]` y `- [x]` se ven como casillas ☐ y ☑.
- El tutorial y el README hablan de las contraseñas, el cumplimiento, los procedimientos y la automatización.

### Arreglado
- Las incidencias abiertas por una regla, un webhook o Kitty decían «Abierta por —»; ahora dicen quién.
- «1 abiertas» en Incidencias.
- El buscador se cerraba solo con Esc dentro del campo; ahora también fuera de él y al cambiar de pantalla.
- Los usuarios de solo vista ya no ven el botón «Ver» de una contraseña que luego no les dejaba verla.
- Las pruebas de integración (API y navegador) vuelven a pasar: esperaban la migración 39 y el instalador de Kitty por
  PowerShell; ahora cubren también Cumplimiento, Automatización y el gestor de contraseñas.

### Seguridad
- La dirección de una credencial solo admite `http://` o `https://` (un enlace `javascript:` ejecutaba código al pulsarlo).

## 2.4.0

### Nuevo
- **Gestor de contraseñas del equipo IT** (Infraestructura → **Contraseñas**, y en la ficha de cada equipo).
  Credenciales de switches, NAS, iDRAC… cifradas, ligadas al equipo y, si quieres, solo para un grupo. **Solo se
  activa con la verificación en dos pasos**: quien lo activa (Administración → Automatización) tiene que tenerla, y sin
  ella no se ve nada. Ver una contraseña pide el código de la app y queda en Actividad y en el historial del equipo. La
  clave que las cifra está en `data/vault.key`, fuera de la base de datos: **guárdala aparte** de las copias.
- **Cumplimiento ENS · RGPD · NIS2**: un informe para auditoría, listo para imprimir o guardar en PDF, con lo que
  catlan ya sabe: inventario, parches (y Windows sin soporte), antivirus, BitLocker, firewall, copias, 2FA, accesos
  remotos y a contraseñas, incidencias y garantías, cada apartado con sus artículos.
- **Procedimientos con checklist**: una página de la wiki con pasos `- [ ] paso` se **ejecuta**, y cada paso guarda
  quién lo marcó y cuándo (altas, bajas, cambio de tóner…).
- **Reglas «si pasa X, haz Y»** (Administración → Automatización): si cae un equipo o un disco pasa del umbral, abre
  una incidencia o crea una tarea en el tablero de alguien. No repite mientras siga abierta.
- **Webhooks de entrada**: Veeam, Synology o cualquier script avisan a catlan por https. Si algo falla se abre una
  incidencia; si va bien queda como evento, y las copias cuentan en Cumplimiento.
- **Nota de salud de la red** de 0 a 100 en el Dashboard (parches, garantías, discos, copias y equipos vigilados), con
  lo que más la subiría.

### Cambia
- **Kitty, todo en Rust y sin PowerShell.** La información del PC (sistema, modelo, nº de serie, Visor de eventos,
  parches, antivirus, BitLocker, firewall y Windows Update) sale de WMI y de la API de Windows. PowerShell solo se abre
  para los **scripts** que IT lanza a mano.
- **Kitty es un servicio de Windows** («Kitty», como SYSTEM): arranca con el PC, sin iniciar sesión, y Windows lo
  vuelve a levantar a los 10 s si se cae o se actualiza. Los Kitty instalados con la tarea programada se pasan solos al
  servicio cuando se actualizan.
- **Instalar sin PowerShell**: descarga `kitty.exe` y pulsa **Conectar este PC**, o, para muchos PCs, como
  administrador: `kitty.exe instalar https://catlan:8080 HUELLA` (la línea sale en **Inventario → Añadir con Kitty**).
  Para quitarlo: `kitty.exe desinstalar`. Ya no existe `/kitty.ps1`.

### Arreglado
- **PCs que salían como desconectados.** Cada 5 minutos Kitty esperaba hasta un minuto a PowerShell antes de enviar, y
  catlan daba el PC por perdido a los 45 s sin noticias. Ahora lo lento se recoge en otro hilo y los envíos de cada 15 s
  no se paran nunca.
- **Kitty no se abría al iniciar sesión** en PCs con una versión anterior a la 2.1.1, y ahora dice por qué en
  `%LOCALAPPDATA%\Kitty\kitty.log`. Un Kitty instalado por http (que no puede actualizarse) abre la ventana y pide
  volver a conectarlo.
- Cambiar la IP o el puerto de un equipo de Hardware borra sus credenciales: no se mandan a otro equipo.
- La copia diaria de la base de datos no frena el monitor y termina aunque Kitty escriba sin parar.

### Seguridad
- `curve25519-dalek` 5.1.0 (RUSTSEC-2026-0620), que usa la copia de configuraciones por SSH.

## 2.3.0

### Nuevo
- **Mapa de red en vivo**. Los esquemas muestran el estado del monitor encima: una conexión se pone en rojo (a
  rayas) si cae el puerto del switch o uno de sus equipos, y engorda con el tráfico del puerto. Al pasar el ratón, los Mbps
  de entrada y salida. Usa lo que ya leen Monitor y Hardware; se refresca solo.
- **Copia de la configuración de switches y routers** (Cisco, HP/Aruba y MikroTik). En el equipo de Hardware, pon un
  usuario SSH en **Editar**: catlan guarda su configuración una vez al día y solo crea una versión nueva cuando algo
  cambia. En la tarjeta **Configuración** se ven las versiones, los cambios línea a línea y **Copiar ahora**. Si cambia,
  avisa por tus canales, pero solo de cuántas líneas cambiaron: el texto lleva contraseñas. La clave SSH del equipo se
  fija la primera vez, y si otro equipo se hace pasar por él, no se le manda la contraseña. Ver y descargar las copias
  es solo para administradores.
- **Puertos saturados, sin falsas alarmas**: un puerto de switch avisa cuando pasa del 90 % de su velocidad durante 5
  minutos seguidos (antes bastaba un pico en una lectura), y el aviso dice desde cuándo. El tráfico de cada boca sigue en
  la tarjeta **Interfaces** del equipo, con su gráfico de hasta 90 días y los errores por minuto.
- **¿Dónde está este equipo?** En el buscador (**Alt+C**), escribe `L:` y una MAC o una IP y pulsa Intro: catlan lee
  la tabla MAC de los switches de Hardware y dice en qué switch, puerto y rack está. Primero sale el puerto de acceso
  (el que tiene pocas MAC), no los troncales donde aparecen todas. La IP se pasa a MAC con la tabla ARP de los
  switches o con lo que cuenta Kitty.
- **SAI / UPS por SNMP** (UPS-MIB estándar, RFC 1628). En Hardware, **Añadir equipo** con el tipo «SAI (UPS-MIB)»:
  se ven la batería con su autonomía, la carga de salida y si tira de red o de batería. Avisa por tus canales cuando se
  va la luz, cuando la batería está baja y cuando vuelve la luz (respeta el silencio y el mantenimiento programado).
  Los SAI que solo hablan NUT, no por ahora.
- **Impresoras en Hardware**: el tipo **Impresora** lee por SNMP el tóner, los tambores y las bandejas de papel de
  cualquier impresora de red (Printer MIB) y los dibuja en barras con lo que queda. Avisa cuando algo baja del 10 %,
  una vez por consumible hasta que se repone; la bandeja manual no avisa aunque esté vacía.
- **Equipos nuevos en la red**. catlan barre solo cada red de **Redes** (de hasta /22) una vez por hora, con calma y
  solo con ping, y avisa por tus canales cuando responde una IP que no está en el inventario ni en el monitor. Avisa
  una sola vez por IP: las ves en **Redes → Equipos nuevos**, donde las das de alta en el inventario o las ignoras.
- **Página de estado** en `/estado`, sin login, para los usuarios: verde, ámbar o rojo de los servicios del Monitor que
  elijas, con el nombre público que les pongas, y el título de las incidencias abiertas que publiques (casilla nueva en
  la incidencia). Viene apagada: se enciende en **Administración → Página de estado**. No enseña hosts, IPs, nombres
  internos ni el detalle de los fallos.
- **Tráfico: quién gasta el ancho de banda**, por NetFlow v5 y v9, IPFIX y sFlow v5. Arranca catlan con
  `CATLAN_FLOW_PORT=2055` (o 6343) y manda ahí el NetFlow o sFlow de tus routers y switches: en **Tráfico** salen los
  que más envían, los que más reciben y las aplicaciones (HTTPS, DNS, RDP…) de la última hora, el último día o la
  semana, con el nombre del inventario. Viene apagado, solo acepta lo que llega desde la IP de un equipo de Hardware y
  guarda 7 días, sumado por minuto.

## 2.2.2

### Arreglado
- **Diálogos con casillas** (Nuevo aviso, Añadir usuarios…): cada casilla, de su tamaño y con su texto al lado; se
  estiraban a todo el ancho y el texto quedaba lejos.
- **Kitty, chat**: la conversación es un panel alineado con las pestañas, con aire alrededor.
- **Kitty, Este PC**: en «Red», el tiempo encendido, las IP y la dirección de catlan ya no se salen de la tarjeta; las
  direcciones van a todo el ancho y cada IPv6 cabe en una línea.

## 2.2.1

### Cambia
- **catlan.exe y kitty.exe tienen icono**: el gato de catlan y el de Kitty, en el Explorador, la barra de tareas y el
  Administrador de tareas. Los PCs reciben la Kitty nueva solos.

## 2.2.0

### Nuevo
- **Fotos de perfil.** En **Mi cuenta → Foto de perfil** cada uno sube la suya (se recorta a 256 px, sin datos de la
  cámara). Sale junto a lo que hace cada técnico en Actividad e historiales; lo que hace Kitty sale con su gato.
- **Imágenes en la wiki** y en las notas: botón de imagen, pegar o arrastrar (JPEG, PNG, GIF o WebP, hasta 8 MB).
- **El chat de Kitty parece un chat**: burbujas por persona, días, hora y caja de escribir abajo (Intro envía).
- **Tarjeta del equipo en las incidencias**: si está conectado, CPU, memoria, disco, sistema, IP, seguridad, parches y
  acceso a control remoto, ficha y estado.

### Arreglado
- Actividad decía «ejecutar» en vez de «ejecutó un script en», y no tenía verbo para encender un PC.

## 2.1.1

### Arreglado
- **La ventana de Kitty no se abría al iniciar sesión** (el gato no salía en la bandeja; abriéndola a mano, Edge decía
  que no podía escribir en su directorio de datos). WebView2 guardaba sus datos junto a `kitty.exe`, en Program Files,
  donde el usuario no puede escribir. Ahora van en `%LOCALAPPDATA%\Kitty`. Los PCs se actualizan solos.

## 2.1.0

### Nuevo
- **Inventario de programas.** Si lo activas en **PCs (Kitty) → Programas**, Kitty cuenta qué hay instalado en cada PC
  (nombre, versión y editor). Se ve en la ficha del PC y se busca con **Alt+C**: «anydesk» dice qué PCs lo tienen y con
  qué versión. Viene apagado y, al apagarlo, se borra lo recogido. Hace falta la Kitty nueva.
- **Parches y seguridad de los PCs.** Kitty cuenta el último parche, los pendientes y si espera un reinicio; un PC con
  más de 30 días sin parchear avisa. Un semáforo en cada PC resume antivirus, firewall, BitLocker y la cuenta
  Administrador de serie.
- **Avisos a los PCs** (PCs (Kitty) → Avisos): un mensaje en la ventana de Kitty de todos los PCs o de unos cuantos.
- **Conversación con el usuario del PC.** En una incidencia abierta desde Kitty, «Que la vea … en Kitty» manda la nota
  a su ventana, y el usuario contesta desde «Mis avisos».
- **Captura al avisar** y **autoayuda**: Kitty adjunta una captura si se pide y sugiere las páginas de la wiki marcadas
  con «Sugerir en Kitty».
- **Scripts de PowerShell** (PCs (Kitty) → Scripts, solo administradores) en uno o varios PCs, con la salida en la
  ficha del equipo.
- **Archivos en el control remoto**: enviar uno al PC o pedir uno, hasta 20 MB.
- **Encender un PC** desde su ficha (Wake-on-LAN).

### Cambia
- **Barra lateral por grupos** que se pliegan (y se recuerdan): Vigilancia, Servicio, Infraestructura, Conocimiento y
  Ajustes. Todo lo que tenía ruta propia tiene ahora su entrada o su pestaña: **Syslog** de todos los equipos,
  **Caducidades**, **Mis tareas**, **PCs (Kitty)** (con los que piden entrar y los programas) y
  **Monitor → Mantenimientos**, la lista de todo lo silenciado o programado.
- **Salud** se llama **Hardware** y solo lleva lo de SNMP; los PCs con Kitty van en **PCs (Kitty)**, con su propio aviso.
- **Opciones** pasa a ser **Administración** (General · Usuarios y grupos · Sistema); el cajón de Ajustes y el menú de la
  cuenta se juntan en **Mi cuenta**. Las direcciones de antes (`#/opts`, `#/cad`, `#/tablero`…) siguen funcionando.
- «Nuevo» sigue el orden de la barra y añade comprobación, equipo por SNMP, caducidad, red y PC con Kitty.

## 2.0.0

**Hay que reinstalar Kitty en los PCs** (el mismo comando de Inventario → Añadir con Kitty). Las Kitty de antes siguen
enviando el estado, pero sin control remoto ni actualizaciones hasta que se reinstalan.

### Nuevo
- **Usuarios del dominio**: login con Active Directory (LDAPS, bind con el propio usuario) y con OIDC (Entra ID, Google
  Workspace, Keycloak) con PKCE. Sus grupos del dominio dan el admin y los grupos de catlan. Se configura en
  **Opciones → Inicio de sesión con el dominio**; los usuarios locales, `admin` incluido, siguen entrando siempre.

### Por dentro
- **Servidor nuevo** (tokio + hyper + axum): las conexiones se reutilizan (keep-alive) y ya no hay un hilo por conexión.
  Lo de seguridad sigue igual: HTTPS y HTTP en el mismo puerto, lo que se sirve en claro, cabeceras, proxies de
  confianza, 503 y 64 conexiones por IP, y 10 s para mandar cada petición.
- **Control remoto por WebSocket**: la pantalla llega en cuanto cambia y el ratón y el teclado van al PC sin esperar al
  siguiente fotograma. Las Kitty de antes siguen funcionando por HTTP.
- **Salud se refresca sola** al llegar lecturas nuevas (como mucho cada 5 s), en vez de preguntar cada 15 s.
- Por dentro: las rutas de la API son tablas con el permiso de cada una, comprobado en un solo sitio y con una prueba
  por ruta.
- La web, partida en archivos HTML, CSS y JS en `src/ui/`; se sigue sirviendo como una sola página dentro del
  ejecutable.

### Seguridad
- **HTTPS siempre.** Sin `CATLAN_CERT`, catlan crea un certificado autofirmado en `data/tls.pem` y enseña su huella al
  arrancar y en Salud de catlan. En claro (HTTP) solo responde al propio equipo, a los proxies de `CATLAN_PROXIES` y a
  la telemetría de las Kitty antiguas; la web redirige a https.
- **Kitty anclado a catlan.** El comando de instalación lleva la huella del certificado: PowerShell, curl y Kitty solo
  hablan con ese. El instalador comprueba el SHA-256 de `kitty.exe` antes de ponerlo.
- **Control remoto, login y actualizaciones de Kitty, solo cifrados.**
- Cabeceras contra clickjacking (CSP con `frame-ancestors 'none'`, `X-Frame-Options`) y HSTS con certificado propio.
- Detrás de un proxy, la IP del cliente sale de `X-Forwarded-For` solo si el proxy está en `CATLAN_PROXIES`.
- Límite de intentos de login también por usuario, no solo por IP.
- Escrituras desde otra web bloqueadas también cuando el navegador no manda `Origin` (`Sec-Fetch-Site`).
- El syslog se marca «sin verificar» en la ficha: llega por UDP sin firma.
- En Docker, catlan corre como un usuario sin privilegios.

### Robustez
- Conexiones lentas (slowloris): 10 s para mandar la petición y 64 conexiones como mucho por IP. Si está lleno, responde
  503 y lo cuenta en Salud de catlan.
- Ping: sin el comando `ping` o sin permiso para ICMP, prueba por TCP en vez de dar el equipo por caído.
- El monitor se vuelve a arrancar solo si su hilo se para.
- **Cuánto se guarda**, en Opciones → Salud de catlan: días de pings y lecturas en bruto, de syslog y de resúmenes por hora.
- Prueba de carga (`tests/carga.py`): 3.000 Kitty cada 15 s sin errores (ver «Requisitos y límites» en el README).

### Desarrollo
- CI con `cargo fmt --check`, `cargo clippy -D warnings`, `cargo audit` y tests de la web en un navegador (Playwright).
- Rust 1.88 como mínimo.
- `SECURITY.md` con cómo avisar de fallos y el modelo de amenazas.

## 1.x

- **Programas en los PCs.** En **Opciones → Programas en los PCs** eliges programas por su id de winget (Chrome,
  7-Zip, Firefox…). Kitty los **instala** en todos los PCs y los **mantiene actualizados** cada hora. En cada programa
  ves en cuántos PCs está bien o ha fallado, y en la ficha de Salud de cada PC, cómo le fue.
- **Kitty se actualiza solo.** Cuando pones un `kitty.exe` nuevo junto a catlan, cada PC lo detecta en unos minutos, lo
  descarga, comprueba que llega entero (sha256) y se reemplaza. Ya no hace falta volver a pegar la línea de instalación.
- **catlan se actualiza solo** (opcional). En **Opciones → Salud de catlan → Actualizaciones**: buscar la versión nueva
  en GitHub, «Actualizar ahora» o activar «Actualizar solo» (una vez al día). Descarga, comprueba el sha256, se reemplaza
  y se reinicia. Si reparte `kitty.exe`, también lo actualiza, y con él a todos los PCs.
- **Control remoto con Kitty.** Desde la ficha del equipo o desde Salud, un técnico pide conectarse a un PC, y la
  persona que lo usa lo **acepta o lo rechaza** en su pantalla. El técnico ve la pantalla en el navegador y usa el ratón y el
  teclado. El PC no abre ningún puerto, porque todo pasa por catlan. El usuario puede cortar cuando quiera, y en el historial
  del equipo queda quién se conectó, cuándo y cuánto tiempo.
- **Kitty casi en directo.** Cada PC envía su estado **cada 15 segundos** y Salud se refresca sola cada 15 s. La
  ventana de Kitty comprueba la conexión cada 3 s y ya no dice «sin conexión» por un corte suelto.
- **Cerrar Kitty requiere un administrador.** «Salir de Kitty» pide usuario y contraseña de un **admin de catlan**,
  y el código de la verificación en dos pasos si la tiene. El cierre queda anotado en el historial.
- **Kitty como servicio.** `kitty servicio` se queda en marcha como SYSTEM desde que arranca el PC, aunque no haya nadie
  con la sesión iniciada. El gato de la bandeja se abre solo al iniciar sesión.
- **Mis tareas y notas.** En Incidencias, un tablero personal (solo lo ves tú) con columnas que se arrastran, junto a las
  incidencias de tus grupos.
- **Enlaces a incidencias en la wiki.** `[[INC-n]]` enlaza una incidencia, y en su ficha aparece en «Enlazada desde».
- **`catlan restablecer` más seguro.** Si no encuentra la base de datos, no crea una nueva y te dice cómo indicar la
  carpeta correcta.
- **Nuevo logo** de catlan y de Kitty, con kit de iconos y guía de uso en [`docs/logo/`](docs/logo/README.md).
