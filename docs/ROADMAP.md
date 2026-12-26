# Roadmap

> Plan rehecho el 25/09/2026 tras la [revisión del alcance](historico/revision-alcance.md) (decisiones D54–D63). Se basa en [DECISIONS.md](DECISIONS.md). Cada fase es útil por sí sola y entrega **código y documentación** (D12).

## Qué producto es, en una frase

**Kosmotheka** (D70): una app libre para catalogar lo que tienes (libros, cómics, juegos de mesa, películas, series, videojuegos, música y cualquier otra cosa) en **bibliotecas** que compartes con quien quieres, con permisos, **sin cuenta** por la red local o **con cuenta** a través de la nube.

## Visión general

| Fase | Nombre | Qué se puede hacer al terminarla | Estado |
|---|---|---|---|
| 0 | Esqueleto | Compilar en Linux, Windows y Android, con CI | ✅ |
| 1 | Catálogo en el escritorio | Catalogar libros en el escritorio | ✅ |
| 2 | Móvil y sincronización local | «¿Lo tengo ya?» en la tienda; sincronizar por wifi | ✅ (la sincronización por wifi, probada en dispositivos con la app rehecha) |
| 3 | Diseño del nuevo modelo | Saber cómo se ve y se usa todo lo decidido, antes de construirlo | ✅ |
| 4 | Bibliotecas | Varias bibliotecas por dispositivo, compartidas una a una | ✅ |
| 5 | Personas, roles y peticiones | Mi hijo ve la familiar, marca lo leído y pide; yo apruebo | ✅ |
| 6 | Catálogo general | Cualquier tipo de cosa, series, lo que falta y lo que deseo | ✅ |
| 7 | La nube | Registro con email, sincronizar a distancia, todos los proveedores | ✅ (cerrada el 25/10/2026) |
| 8 | Publicación | La app en la tienda de Android y una landing | En curso: la 1.0.0, publicada en Google Play (acceso a producción aprobado el 22/11/2026); la 1.0.1, preparada el 26/12/2026 |

Las fases terminan en la 8, el lanzamiento (decidido el 24/10/2026). Lo que viene después son **temas en orden de prioridad**, sin número; cada uno dice qué fase era, para que las decisiones y notas antiguas que la citan se sigan encontrando:

| Tema | Qué trae | Era |
|---|---|---|
| Tras el lanzamiento | Foto propia de portada, lo que digan los testers, avisos, seguridad del servidor, emparejar más fácil | — |
| Vida de la biblioteca | Préstamos, regalos, estadísticas | Fase 9 |
| Herramientas de estantería | Inventario, etiquetas QR, IA | Fase 10 |
| Servicio | Organizaciones, panel, web para el personal | Fase 11 |

Las fases cerradas están en el [anexo](#anexo-fases-completadas).

**Transversal:** el diseño de la interfaz. La Fase 3 fija la base, y después se trabaja con Claude Design fase a fase y tema a tema. La app tiene que seguir los patrones de Android (navegación inferior, menú lateral…), con una sección de ayuda ([brief](design/brief.md)).

---

## Fase 8 — Publicación

- **Plan de la fase:** [plans/fase-8.md](plans/fase-8.md), con hitos, orden y preguntas (16/10/2026).
- ✅ **Portadas que viajan entre dispositivos (D82, aceptada el 24/10/2026), antes de la próxima versión:** hoy ninguna portada pasa a otro dispositivo, ni por la red local ni por la nube. Las imágenes viajan como ficheros por su hash, reducidas a ~800 px en WebP, primero por la red local y después por la nube (200 MB por biblioteca). Plan por partes en [plans/d82-portadas.md](plans/d82-portadas.md). **Hecho el 24/10/2026 y probado en dispositivos con la 0.5.0**: por wifi y por la nube (el móvil solo con datos).
- **Google Play:** cuenta de desarrollador (25 $, una vez), prueba cerrada con al menos 12 personas durante 14 días, y verificación de identidad. *En marcha (24/10/2026): la prueba cerrada funciona con la 0.4.0 (una persona ya la instaló desde ella) y la 0.5.0 está en revisión; los testers se apuntan con un grupo de Google. Faltan las 12 personas y sus 14 días.* *20/11/2026: prueba cerrada superada y acceso a producción pedido (Google tarda hasta 7 días). La 1.0.0, preparada en `chore/release-1-0-0`, se etiqueta al recibir el sí; esa vez se pasa de la prueba cerrada a producción en Play Console.* Antes de pedir el acceso a producción: **la ficha y el formulario de seguridad de los datos, repasados contra lo que hace hoy la app** (la cuenta, GameUPC, las portadas en la nube).
- ~~**F-Droid**~~ — descartado por el maintainer (16/10/2026): con la verificación de desarrolladores de Google y la app ya en Google Play, no compensa. De paso, el escáner (`tauri-plugin-barcode-scanner`) puede seguir con ML Kit a través de Google Play Services, que es lo que F-Droid no admitía.
- ✅ **Landing pública** (02/10/2026): web estática de Claude Design en `web/`, publicada en kosmotheka.com con inicio, cómo funciona, descargas, el proyecto y privacidad, en español e inglés ([web.md](publicacion/web.md)). Con enlace al código desde el 22/10/2026.
- **Experiencia de uso del alta y la ficha** (prueba del 05/10/2026): hecho lo urgente (escáner, BNE, editar en su propia pantalla, idioma, portadas); lo que falta, en [ux-escanear-y-editar.md](testing/ux-escanear-y-editar.md#pendiente). En esta fase (8.7), solo lo que moleste a los testers de la prueba cerrada.
- ✅ **Bienvenida al primer arranque (D91)** (05/10/2026): pocas pantallas que se pueden saltar: los datos se quedan en el dispositivo, escanear (solo en el móvil), los catálogos públicos con su interruptor (activados por defecto) y qué se envía, y compartir. Se vuelve a ver desde Ayuda. `WELCOME_VERSION` sube cuando se añade un servicio, y entonces sale otra vez a todos. La pantalla de los servicios que van a través del servidor, hecha el 25/10/2026: sale al entrar con una cuenta en un servidor que los ofrece, con un interruptor por servicio, y otra vez si ese servidor añade uno o se cambia de servidor (`server-services-dialog.tsx`, lo visto se guarda por servidor en `local_state`).
- ✅ **Pantalla de «Novedades» tras actualizar** (acordado el 13/10/2026, hecha el 16/10/2026): `app/src/whats-new.json` (`next` hasta que el maintainer da número; al publicar se renombra), `whats_new.rs` decide qué versiones faltan por ver (base 0.2.0 para quien ya tenía la bienvenida; una instalación nueva no ve nada), `npm run check:whats-new` en la CI y la regla en `AGENTS.md`. Sale tras la bienvenida, nunca a la vez; se relee desde «Acerca de». Las líneas con `switch` (`source:<id>`, `google_books_via_server` o `check_updates`) salen arriba con su interruptor. Lo que sigue es el acuerdo original. Por transparencia: quien actualiza ve qué ha cambiado, sin tener que buscarlo.
  - **Sale una sola vez**, con lo nuevo desde la última versión que esa persona vio; si se saltó varias, las ve juntas. Se puede volver a consultar desde «Acerca de».
  - **De tres a cinco líneas por versión, escritas para personas.** No entran los arreglos internos ni las refactorizaciones.
  - **Lo que cambia qué sale del dispositivo va siempre y arriba, con su interruptor** (una fuente de datos nueva, por ejemplo). Sustituye a repetir la bienvenida entera, que es lo que se hizo con la Library of Congress.
  - **Un solo fichero dentro de la app, en español e inglés, con una línea por cambio**, escrita cuando se hace el cambio y no al publicar. De ahí sale también el texto de [novedades](publicacion/novedades.md) de Google Play.
  - **Para no olvidarse:** una regla en `AGENTS.md` (un cambio que un usuario notaría no está terminado sin su línea de novedades) y una comprobación automática que falla si la versión de la app no tiene su entrada. La comprobación asegura que hay entrada, no que esté completa.
  - Se descartó generarlo desde los mensajes de commit: sale un texto para programadores.
  - Piezas: el fichero, la pantalla, guardar la última versión vista (como la de la bienvenida) y la comprobación.
- **La ayuda de la app:** las páginas «A» del [índice de la documentación pública](plans/documentacion-publica.md), las que hacen falta antes de pasar a producción, enlazadas desde la Ayuda. *25/10/2026: las páginas «A» ya están en docs.kosmotheka.com, salvo «Préstamos», que espera a que existan; la Ayuda de la app suma la nube y las personas, y cada tema enlaza con su página.* La documentación para montar un servidor ya está publicada en docs.kosmotheka.com («Monta tu servidor»).
- ✅ **Abrir el repositorio con su historial (D90)**, hecho el 22/10/2026 en `kosmotheka/kosmotheka`, con aviso privado de vulnerabilidades y escaneo de secretos. Lo que se acordó: escaneo de secretos de todo el historial, `git filter-repo` para quitar lo interno, autor `noreply` y sin líneas `Claude-Session:`; ensayo en una copia, `git bundle` de respaldo y subida a un repositorio nuevo, `kosmotheka/kosmotheka`; el privado se borra después. La documentación de trabajo pasa a una carpeta ignorada dentro de `docs/`, que es su propio repositorio privado.
- ✅ **Documentación en docs.kosmotheka.com (D90)**, publicada el 22/10/2026. Lo que se acordó: Markdown en el repo, convertido con un generador estático (Starlight propuesto) y desplegado solo al cambiar `main`. La landing también deja rsync y pasa a desplegarse sola.
- ✅ **Antes de abrir el repositorio** (auditoría 03/10/2026, hecho el 22/10/2026): activar en GitHub el aviso privado de vulnerabilidades (*Settings › Code security › Private vulnerability reporting*), al que remite `SECURITY.md`. Pantalla «Licencias» en la app (hecha el 16/10/2026): `app/src/licenses.json` se genera con `npm run licenses` (cargo-about en Docker para las crates, el bundle de Vite para npm, `app/licenses/extra.json` a mano para Android y SQLite) y `npm run check:licenses` en la CI avisa si cambia lo que se publica. ML Kit y Play Services salen con sus términos, no como un aviso.
- ✅ **Publicar versiones (D74)**, funcionando desde la 0.4.0 (24/10/2026); con la 0.5.0, el `.aab` llega solo a la prueba cerrada de Play. Lo que se acordó: un workflow que, al subir una etiqueta, crea un *release* en borrador en GitHub con los instaladores de Linux y Windows (nombres sin versión, para enlazar siempre a la última) y sube el `.aab` firmado a la pista de prueba de Google Play. La primera subida a Play es a mano; las claves, en los secretos de GitHub y con copia fuera del repositorio. Android, solo en Google Play, sin APK para descargar.
- **Linux para todos (D74):** el `.deb`, `.rpm` y AppImage, compilados en Ubuntu 22.04 en el CI (valen de la 22.04 en adelante); la **Snap Store** para Ubuntu 20.04 y cualquier Ubuntu, con un clic desde el centro de software (Flathub, en «Tras el lanzamiento»). *24/10/2026: `.deb`, `.rpm` y AppImage publicados; la snap, probada en Ubuntu 20.04 y subida a la tienda, espera su revisión manual (el permiso de D-Bus) y aún es privada.* *11/11/2026: el permiso de D-Bus, aprobado en el foro de Snapcraft; 12/11/2026: la 0.8.0, pública en *stable* e instalada desde la tienda por el maintainer. La web y la guía ya enlazan con `snapcraft.io/kosmotheka`; la tienda compila cada push a `main` en *edge* y cada versión se pasa a *stable* a mano.*
- ✅ **Página de descargas** en la landing, con los ficheros de verdad desde el 24/10/2026 (siempre la última versión) y el histórico de *releases* de GitHub. En estática, con enlaces a la última versión de GitHub; si pasa a Symfony, rutas `/download/{plataforma}`.
- **Leer con la cámara: el ISBN impreso y la estantería** (adelantado de la Fase 10 el 24/10/2026; el maintainer: «es parte necesaria de la UX», aunque no sea perfecto y sin IA). Con el plugin de reconocimiento de texto, que está casi hecho en su propio repositorio, y puede llegar durante la prueba cerrada como una actualización. *25/10/2026: el plugin, publicado (0.1.1 en crates.io y npm, `kosmotheka/tauri-plugin-text-recognition`, publicación desde la CI sin tokens); **el ISBN impreso, hecho y probado en un móvil**: «Foto del número» en el escáner de «¿Lo tengo?» y de «Añadir», la cámara del sistema, ML Kit en el móvil y `Isbn::find_in_text`, que solo da por bueno lo que confirma el dígito de control (una contraportada entera, en algo más de un segundo); si la foto tiene varios ISBN, la persona elige el suyo. **Límites asumidos** (decididos con el maintainer el 25/10/2026, documentados en la guía «Añadir un libro»): solo en Android, como el escáner (el ordenador no tiene cámara); y en «Añadir», «Escribir el número» saca el teclado numérico, que no tiene la X de algunos ISBN-10 (para esos, la foto, «¿Lo tengo?» o el cuadro de búsqueda). La foto de balda queda para después: en dos pruebas leyó bien los lomos de letra normal y mal los de letra estrecha o decorada; se hará como ayuda para la carga inicial, buscando cada línea en los catálogos como filtro, con una balda por foto y la guía en pantalla. **La foto de balda, hecha el 25/10/2026, a falta de probarla en un móvil:** «Foto de una balda» en «Añadir» (no para quien solo pide), con la guía antes de la foto, el tipo elegido y la foto hecha o elegida de la galería; en el ordenador, un aviso de que se haga desde un móvil emparejado (decidido con el maintainer: otro lector de texto para el ordenador no compensa); el móvil lee los lomos, `shelf::queries` quita lo que no puede ser un título (poca confianza, pocas letras, más cifras que letras) y busca cada línea y las dos primeras de cada bloque juntas, como mucho 40; `shelf::first_match` solo da por bueno un resultado cuyo título es lo leído (todas sus palabras, con alguna letra mal leída en las largas, y poco más), así que la línea del autor no trae sus otros libros. La persona marca qué añadir, con los datos de ejemplar para todas; lo no encontrado se puede buscar a mano. Los textos leídos van a los catálogos como una búsqueda escrita: dicho en la privacidad y en «Qué sale de tu dispositivo».*
  - **Leer el ISBN impreso con la cámara** (05/10/2026), para cuando el código de barras es una etiqueta de tienda: reconocimiento de texto en el propio móvil (ML Kit, sin red), buscar un número que empiece por 978 o 979 y comprobar su dígito de control. No hay plugin de Tauri para esto: se escribe uno y se publica como **plugin libre de Tauri** (MIT o Apache 2.0), como las passkeys. El mismo plugin sirve para la foto de balda sin IA. En **su propio repositorio**, como aporte a la comunidad; la app lo usa como una dependencia más (decidido el 17/10/2026, [notas](research/ia-reconocer-imagenes.md#el-plugin-de-tauri-que-hay-que-escribir)). Mientras tanto, el escáner salta los códigos de tienda y deja escribir el número.
  - **Foto de balda** para la carga inicial (sin IA, hecha el 25/10/2026): OCR local y, si no basta, IA (D19, D20). Primera prueba con fotos reales, el 12/10/2026: [notas](research/foto-estanteria.md). **Orden decidido el 17/10/2026:** primero sin salir del dispositivo (vía 3 de D19, con el plugin); la IA sigue en la Fase 10, con la app ya en producción ([Symfony AI y lo que haría falta](research/ia-reconocer-imagenes.md)). *Probada el 25/10/2026 en el móvil del maintainer: la cámara y «Elegir una foto» funcionan, pero encuentra pocas obras por balda. Vale así («algo ya hace»), con margen de mejora: medir con sus fotos (pendiente, con los textos leídos fuera del repositorio), recortar cada lomo y leerlo solo, o la IA.*
- ✅ **«Invitar», más a mano** (25/10/2026, el maintainer no lo encontraba; hecho el mismo día: un botón «Invitar» en cada biblioteca de la nube que se administra, en «Compartir y dispositivos»): hoy está al final de «Personas y permisos» (arriba a la derecha en el ordenador), y solo para quien administra una biblioteca subida a la nube. Un acceso «Invitar a alguien» en «Compartir y dispositivos», donde se busca lo de compartir, que lleve a la misma pantalla.
- ✅ **Instalaciones anteriores (D103)**, hecho el 25/10/2026: reinstalar la app dejaba el dispositivo viejo en «Personas y permisos» para siempre. Cada dispositivo dice cuándo hizo su último cambio, y la instalación nueva ofrece quitar sus anteriores de una vez (quien administra).
- **Hecho cuando:** cualquiera puede instalarla desde la tienda.

---

## Tras el lanzamiento

Ordenado en el repaso del 24/10/2026: va después de la Fase 8, antes que los demás temas. Primero la lista numerada, en este orden; después, lo que no tiene orden y se hace cuando toque.

1. ✅ **Foto propia de portada** (24/10/2026, prioridad alta; hecha el 25/10/2026: «Hacer una foto» o «Elegir una imagen» en la ficha, reducida y derecha, sin los datos de la foto, por el mismo camino que las demás portadas; tras probarla el maintainer, toda la portada se toca y abre una ventana con botones grandes, que además busca la portada otra vez en los catálogos con el ISBN, el título y la autoría corregidos): con la cámara o una imagen del dispositivo; hoy el botón está desactivado en el formulario. Con el transporte de D82 hecho, pasa por la misma reducción y viaja igual («Después, aparte» en [plans/d82-portadas.md](plans/d82-portadas.md)). Entra antes si lo piden los testers.
2. **Pulir lo que digan los testers**, un punto que no se cierra: se va cogiendo de la lista. Lo que quedó de la Fase 6, no urgente:
   - Series en escritorio: ~~la página de una serie se abre como diálogo y no como página~~ (*se queda como diálogo, decidido con el maintainer el 27/10/2026: «me gusta como está, no lo toquemos»; se vuelve a mirar si hace falta*); ~~reordenar es solo con números (sin arrastrar)~~ (*hecho el 27/10/2026: en «Editar», cada obra se arrastra por su asa, con el ratón o el dedo; los números se quedan y las obras y los huecos se corren, como en una lista; el número se sigue pudiendo escribir. Sin desplazar la lista sola al llegar al borde: en una saga larga, mejor el número*); ~~las filas no muestran año, formato ni el aviso «necesita»~~ (*hecho el 26/10/2026: cada fila dice año y formatos, y avisa en ámbar si necesita una obra que nadie tiene*).
   - ✅ La ficha dice «Nº 2» de una serie en lugar de «2 de 6».
   - ✅ **Sagas y colecciones** (25/10/2026, el maintainer: «las series no se entienden»): «Series» chocaba con las series de televisión, estaba en el menú entre cosas de administrar y la pantalla no decía para qué servía. Ahora se llaman «Sagas y colecciones» (la saga con orden, la colección sin él; en el código sigue siendo `series`), son una vista más del catálogo (en el ordenador, junto a «Lo tengo · Me falta · Todo»; en el móvil, junto al número de obras; tras probarlo, el maintainer las devolvió al menú de la biblioteca, que en el móvil se agrupa ya como en el ordenador (todo el menú en un solo scroll, los nombres largos en dos líneas y como mucho tres bibliotecas, la abierta y las dos últimas abiertas en ese dispositivo, más «Ver todas»), y se llega también desde «Me falta») y la pantalla explica qué son, cómo empezar, y enseña portadas y una barra con lo que tienes de cada una. Probándolo en el móvil salió que un número ocupado escondía una obra: ahora la pantalla nunca esconde ninguna, y meter una obra en un número ocupado corre las siguientes un puesto hasta el primer hueco (decidido con el maintainer).
   - ✅ Filtros: el género y la etiqueta activos se ven dos veces en la barra. *Hecho el 25/10/2026: solo en su botón, que dice cuántos hay si son varios («Etiqueta · 2»).*
   - ✅ Móvil: elegir géneros y etiquetas usa menús, no las hojas que dibujó Design. *Hecho el 26/10/2026: los géneros, en una hoja desde abajo con casillas grandes y «Hecho»; atrás cierra la hoja y no el formulario. Las etiquetas ya eran como en el diseño (autocompletar o crear en el propio campo).*
   - Proveedores en escritorio: ~~es un diálogo, no la página de Ajustes que dibujó Design~~ (*se queda como diálogo, decidido con el maintainer el 27/10/2026: «está bien así, no molesta»*); ~~«Cómo buscar mejor» no tiene página de ayuda aún~~ (*hecha el 27/10/2026: `search-better` en la guía, es y en, enlazada desde «Proveedores de datos» y desde «Añadir un libro»*).
   - El formulario: ~~el código de barras no tiene botón de escanear (solo el ISBN)~~ (*hecho el 26/10/2026: en el móvil, un botón junto al campo abre la cámara*), y la portada propia está desactivada (punto propio arriba, «Foto propia de portada»).
   - Revisar en la app real los desplegables que se abrían fuera de la pantalla (se arreglaron dos).
   - ✅ Escritorio, ventanas y anchos (25/10/2026, el maintainer): «Al día» y «Sincronizado hace…» se partían en la barra de arriba, que a 1024 px dejaba fuera «Añadir»; los dispositivos se salían de la tabla de «Personas y permisos»; los ajustes, en un diálogo de 384 px; la bienvenida, con el texto en el centro y los botones en las esquinas. Hecho: estado de sincronización en una línea con el texto entero en su tooltip, botones secundarios solo con icono por debajo de 1280 px, diálogos más anchos (los ajustes, «Acerca de», «Novedades» y los que no fijan ancho), la Ayuda más ancha y la bienvenida con los botones bajo el texto en el ordenador. Tras verlo el maintainer: las novedades, más anchas y con el cuerpo de los diálogos con scroll bajo un título fijo; «Búsquedas a través de tu servidor», con el botón bajo el texto como la bienvenida; «Personas y permisos» y «Compartir y dispositivos», a todo el ancho, para que el botón de arriba a la derecha case con lo de debajo.
   - Proveedores (D83): ✅ el aviso de un proveedor que falla se va antes de leerlo; debe quedarse junto al resultado, con enlace a Proveedores. *Hecho el 25/10/2026: un aviso bajo el cuadro de búsqueda de «Añadir», en «¿Lo tengo?» (donde no salía nada) y en el formulario, que se queda hasta la siguiente búsqueda y, si una clave lo arregla, lleva a Proveedores de datos.* ~~Botón de ayuda en cada clave, con enlace a la página donde se crea~~ (*el enlace «Cómo conseguir una clave» existía desde el 29/09/2026, pero era el único de la app que no salía al navegador del sistema; arreglado el 29/10/2026, rama `fix/get-key-link`, a falta de probarlo en el móvil*). ~~Investigar la Biblioteca Nacional de España como fuente~~ (*es la primera fuente de libros desde el 05/10/2026*).
   - ✅ Emparejar con QR: un enlace a Kosmotheka en Google Play junto al código, para quien aún no tiene la app instalada. *Hecho el 25/10/2026: bajo el QR, «¿El otro dispositivo aún no tiene la app?» cambia el QR por otro (nunca dos a la vez: la cámara leería cualquiera) y el enlace a la página de descargas de la web, no a la tienda: ya dice dónde está cada versión y seguirá bien cuando Android salga de la prueba cerrada, sin cambiar la app.*
   - ✅ Exportar e importar CSV: siguen siendo solo de libros. *Hecho el 26/10/2026: un solo CSV con la columna `kind` y las columnas propias de cada tipo, géneros y etiquetas; los CSV de antes (solo de libros) se siguen importando.*
   - Wikidata: ~~muchos cómics no están clasificados como cómic allí, y los juegos de mesa casi nunca tienen autor~~ (*mejorado el 27/10/2026: los cómics que son «serie limitada», «álbum de historieta», «comic book» o «tira cómica» ya salen, como Watchmen, Maus o los álbumes de Astérix; el diseño de un juego se lee de «diseñado por», «creador» o «desarrollador», con todas sus personas. Siguen sin salir los que Wikidata solo clasifica con clases más concretas, y un juego que no tiene ninguna de las tres*); GameUPC no da jugadores ni duración.
3. **Avisos: Mercure en producción y notificaciones push** (juntados el 24/10/2026, «avisar de los cambios»). Mercure, los avisos al momento con la app abierta, ya está hecho en código (7.3) y apagado en producción: la app se pone al día al abrirse. Las push, con la app cerrada (D75), **cuando la app esté en producción** (decidido el 17/10/2026): FCM; UnifiedPush quitado el 16/10/2026. Para empezar: petición nueva, petición aceptada o rechazada, invitación aceptada. Con el permiso de notificaciones y Ajustes de avisos.
4. **Seguridad del servidor** (sale de la Fase 7 el 24/10/2026: no es urgente, hoy no hay carga y el servidor admite muchas bibliotecas; antes de anunciarlo a lo grande, como en r/selfhosted): una sesión con el maintainer, proporcionada a un VPS pequeño y compartido. Lleva, entre otras cosas, un tope de bibliotecas por cuenta y de operaciones por biblioteca (visto al revisar D82: con el registro abierto, una cuenta podría hacer crecer la base de datos sin freno). *D106 (29/10/2026): como mucho 50 bibliotecas en la nube por cuenta; el tope de operaciones, aplazado hasta que haga falta.* **Vigilar el servidor gratis** (pedido por el maintainer el 29/10/2026): buscar una herramienta gratuita y ligera que avise de un uso raro (una cuenta que crece de golpe, el disco que se llena, picos de peticiones), proporcionada al VPS: por mirar, desde una alarma de disco hasta algo como Netdata o Uptime Kuma, o un comando programado propio que lo mire y mande un correo. Las copias de PostgreSQL, que también iban en esta sesión, ya están hechas (18/10/2026).
5. **Emparejar más fácil** (*25/10/2026: ✅ cerrado. El código corto, como un número de 6 cifras que se escribe en el otro dispositivo, probado entre el portátil y el móvil del maintainer ([plan](plans/d88-emparejar.md)) y publicado en la 0.7.0. Que los dispositivos de una biblioteca se encuentren solos se descartó: en una familia gana poco y en una biblioteca grande abriría el móvil de cada uno a desconocidos (razones en D88)*) (24/10/2026; [D88](DECISIONS.md), aceptada el 25/10/2026 con las respuestas a lo que quedaba por decidir): un código corto en lugar del de unos 350 caracteres, que no se puede teclear en un móvil (propuesta: comparar un número de 6 cifras en las dos pantallas, como Bluetooth), y emparejar una vez para que los dispositivos de una biblioteca se encuentren solos en casa. Las dos piden descubrirse en la red local (mDNS), así que van juntas. Es diseño de seguridad: decisión propia y caso hostil probado antes; mDNS no funciona en redes de invitados y pide permisos nuevos en Android y en la snap. El QR se queda.
6. **Actualizaciones automáticas en el escritorio** (plugin `updater` de Tauri). *27/10/2026: estudiado en [research/actualizaciones-escritorio.md](research/actualizaciones-escritorio.md) y decidido (D104): B en dos pasos.* ✅ **Paso 1, avisar** (27/10/2026): una vez al día al abrir, la app pregunta a GitHub por la última versión publicada y, si hay una nueva, lo dice con «Descargar»; en «Acerca de», el interruptor (encendido por defecto) y «Buscar ahora»; nunca en el móvil ni en la snap. **Paso 2, instalar sola en Windows y la AppImage:** necesita que el maintainer genere la clave de firma (`tauri signer generate`) y la guarde en los secretos de `release` y, de copia, donde la de Android; después, firmas y `latest.json` en el workflow, el botón «Actualizar» y una prueba de N a N+1 en los dos sistemas.

**Sin orden, cuando toque** (no dependen de nada ni bloquean nada):

- **Entrar con llaves de acceso (passkeys)**, además de la biometría (estaba en «Ideas» desde el 01/10/2026; pasa aquí el 27/10/2026, por el feedback de un tester): entrar en la cuenta sin contraseña. Motivo nuevo: el formulario de la cuenta vive en la pantalla de la app, que Tauri sirve desde `tauri.localhost`, y un gestor como Bitwarden guarda la contraseña con ese nombre y esa dirección, no con Kosmotheka y `api.kosmotheka.app` (visto en directo por el maintainer). Salir al navegador para entrar se descartó (27/10/2026): no compensa sacar a todos de la app por quienes usan un gestor; en el ordenador, cada uno lo apaña a mano. Una llave de acceso va ligada al dominio del servidor, así que el gestor la guarda bien. Tauri no tiene soporte oficial (incidencia abierta tauri-apps/tauri#7926), pero existe `tauri-plugin-webauthn` (Profiidev, MIT; Windows, Linux y Android, activo en octubre de 2026): primero evaluarlo y, si le falta algo, colaborar con él antes que escribir otro; si no sirve, uno propio, publicado como plugin libre como el de reconocimiento de texto. En Android necesita `assetlinks.json` con la relación `get_login_creds`. Antes, comprobar qué guarda el gestor de contraseñas de Google, que es el que más gente usa. Mientras tanto, una mejora pequeña por probar: servir la app con un protocolo propio (`register_asynchronous_uri_scheme_protocol`, lo que propone el equipo de Tauri en tauri-apps/tauri#13631), para que en Android y Windows la dirección sea `kosmotheka.localhost` y no la que comparten todas las apps Tauri.

- ✅ ~~**Una ficha juntada con lo mejor de cada catálogo**~~ (el maintainer, 29/10/2026, probando la búsqueda por título en el móvil: la BNE sale casi siempre la primera para un libro en español, pero sin portada). *Descartado juntar el 30/10/2026, tras buscar «el nombre del viento», «el imperio final» e «inferno dan brown» en los catálogos de verdad: cada resultado es una edición distinta (Nova 2021, Nova 2024, Ediciones B, B de Bolsillo…), y juntarlas quitaría justo lo que hace falta para elegir la tuya; entre catálogos casi nunca coincide el ISBN, y juntar por título y autoría pondría la portada de una edición en otra. Hecho en su lugar (30/10/2026): la lista sale en cuanto llega, como antes; después, cada resultado con ISBN y sin portada la pide a Open Library por la ficha de esa edición (la mitad la tiene), y aparece en su sitio con el aviso «Buscando portadas en Open Library…» arriba. Un mismo ISBN repetido por un catálogo sale una vez.*
- ✅ **Que la BNE encuentre un libro escrito con título y autoría** (*hecho el 12/11/2026, para la 0.9.0: si el título exacto no da nada, una segunda búsqueda con todas las palabras en cualquier orden; el índice de títulos de la BNE guarda también la mención de autoría, así que «inferno dan brown» encuentra las ediciones de Booket. La BNE responde en el orden de su catálogo, con los libros electrónicos primero, así que esa segunda búsqueda pide 25 registros y no 10: las ediciones en papel van detrás. Los títulos bien escritos siguen buscando como antes, con una sola petición*) (visto el 30/10/2026 al estudiar el punto anterior): con «inferno dan brown» la BNE no devuelve nada y con «inferno» devuelve cosas sin relación, así que la edición española de Planeta no sale en ninguna. Por estudiar cómo busca `bne::search` (por título solo, o con autor) y si conviene una segunda búsqueda de la BNE sin las palabras que son un autor. Para libros en español, probablemente la mejora que más se notaría.

- **Tests del servidor: que detecten de verdad un fallo** (el maintainer, 08/11/2026: «vamos a mejorar todo lo que se pueda, es el camino a seguir»). La app pasó por pruebas de mutación (`cargo-mutants`, 04/10/2026, [informe](audits/mutaciones-2026-10-04.md)), pero el servidor nunca: lo que es solo suyo (los controladores, la tabla de acceso, la regla de D84 de no fiarse de un id del cliente) solo lo vigilan sus tests y las auditorías. Los permisos de las operaciones sí están cubiertos en PHP por los casos de conformidad que pasan los dos lados (`spec/conformance/`). Lo que lleva:
  - **Pruebas de mutación con Infection**, como con `cargo-mutants`: a mano y no en el CI, antes de una auditoría y al tocar el acceso; empezando por pocos ficheros (`src/Security/`, la tabla de acceso, los controladores de la nube) y después solo lo cambiado (`--git-diff-base=main`). Cobertura con PCOV, que mide lo mismo que Xdebug y mucho más rápido (una herramienta más en la imagen de desarrollo, no en la de producción). Con varios hilos, cada uno necesita su propia base de datos de tests; si no, uno solo. `dama/doctrine-test-bundle` ya está. Comprobar antes que la versión de Infection admite PHPUnit 13. Un informe como el de la app: cada mutante que sobrevive, decidido (test nuevo, visto fallar con el mutante aplicado, o equivalente con su motivo).
  - **Un barrido de las rutas con entrada hostil**: textos más largos que la columna, un array donde se espera un texto, ids que no existen o son de otra biblioteca. Ninguna respuesta puede ser un 500, y cada rechazo devuelve el código elegido a propósito. `V1RoutesNeedASessionTest` ya barre las rutas sin sesión; este iría al lado.
  - **Los tests de rechazo comprueban que nada cambió** en la base de datos, no solo el código de la respuesta.
  - Con lo que salga, la regla de AGENTS.md y la [batería de acceso](architecture/bateria-de-acceso.md) se amplían a lo que haga falta.
- ✅ **Cambiar chrono por `jiff` o `time`** (20/11/2026): el aviso RUSTSEC-2026-0543 declara chrono sin mantenimiento, sin ningún fallo conocido, y está ignorado en `deny.toml` para no bloquear la CI. Solo lo usa `crates/domain`: validar fechas `AAAA-MM-DD` (`acquired_on` y los campos de fecha de las operaciones) y escribir y leer el instante de la papelera (`timestamp_text`, `timestamp_millis`). **Antes de cambiarlo, casos de conformidad en `spec/` que fijen qué fechas valen y cuáles no** (sin ceros, años de cinco cifras, el 29 de febrero, espacios), para que un dispositivo con la librería nueva y otro con la vieja acepten las mismas operaciones. Después, quitar la línea de `deny.toml`. *Hecho el 05/12/2026 con `jiff`, que ya venía con Tauri: 17 casos nuevos en `operation-validation.json`, y los casos destaparon que chrono aceptaba en la app fechas que el servidor y el esquema rechazan (`2026-9-4`, `+2026-01-01`, un espacio delante, el año `0000`, el segundo 60 en la papelera). Ahora la app lee las fechas con la misma regla que el servidor.*
- **Flathub** (sale de la Fase 8 el 24/10/2026), después de la Snap Store (D74).
- **Firmar Windows** (D74): SignPath Foundation lo rechazó el 24/10/2026 («todavía no»); se vuelve a pedir cuando el proyecto tenga uso público. Mientras, sale sin firma y la guía explica el aviso de SmartScreen. Certum Open Source, como alternativa sin decidir.
- **El resto de la documentación pública** (sale de la Fase 8 el 24/10/2026; [índice](plans/documentacion-publica.md)) (*29/10/2026: escrita toda la del índice salvo «Préstamos», que espera a que existan; queda lo que vaya saliendo con cada cambio*): primer índice, con qué material hay para cada página, en [plans/documentacion-publica.md](plans/documentacion-publica.md) (13/10/2026). Antes de escribirla, revisar la de proyectos open source famosos y bien estructurados para inspirarse. Dos públicos: quien usa la app y quien quiere colaborar. Entre otras cosas, explicar bien el motor de sincronización local-first (operaciones, reloj, fusión campo a campo, firmas y permisos) y compararlo con otros enfoques (WebRTC con relé, sincronizar ficheros, servidor central).
- **El método de auditoría, público y repetible** (D90; sale de la Fase 8 el 24/10/2026): se publica qué se audita y cómo (temas, preguntas, reglas, scripts, gravedad, lo que aún no cubre), no los informes ni los hallazgos de nuestro proceso. Una página en la documentación pública separa la parte determinista (cualquiera la ejecuta con Docker; cada salida explicada y cómo interpretarla) de la de juicio (un procedimiento que sigue una persona o cualquier asistente, no solo Claude), y explica cómo avisar de un fallo. El método se revisa cada cierto tiempo con lo que llegue de fuera.

## Vida de la biblioteca (era la Fase 9)

- **Préstamos** salientes y entrantes, con historial y avisos. Basta con que lo apunte quien presta: el otro no necesita la app.
- **Red de préstamo entre amigos:** los dos ven el mismo préstamo y el amigo puede pedir algo prestado. Sin nube, solo dentro del círculo de confianza; con amigos a distancia, a través de la nube ([referentes §3.1](research/referentes.md)).
- **Lecturas sin ejemplar:** libros que te han prestado.
- **Reserva de regalos**, oculta para quien los recibe. **Oculta solo en pantalla** (D69): el deseo lo ve toda la familia; la reserva («lo compro yo»), todos menos quien recibe el regalo. Igual con nube y sin ella.
- **Enlaces para compartir un ejemplar u ofrecerlo en préstamo** a quien no es miembro (D67): un permiso de la biblioteca con token aleatorio, revocable y con caducidad, que muere si el ejemplar se mueve o se borra. Necesita la nube (Fase 7), porque quien lo abre no tiene la app.
- Ejemplar firmado o dedicado, con foto.
- **Estadísticas** de lectura por año y por persona.
- **Copia automática periódica** (D58, cambiado el 03/10/2026): la app guarda su propia copia sin claves cada cierto tiempo y, al reinstalar, ofrece restaurarla. Un ajuste para activarla o desactivarla. Por decidir en detalle: dónde se guarda (solo en el dispositivo, Google Drive u otro servicio), cada cuánto y qué hacer con las portadas si no caben.
- ✅ **Papelera** para deshacer borrados (*decidida el 27/10/2026, D105; hecha el 28/10/2026 y probada en el móvil del maintainer el 29/10/2026; sale en la 0.8.0. La wifi entre dos dispositivos y la nube, a mano tras desplegar el servidor. [Plan](historico/papelera.md)*): lo borrado se guarda 30 días y se restaura tal cual; editores y administradores; con selección múltiple, que servirá también para añadir varios resultados de una búsqueda.

## Herramientas de estantería (era la Fase 10)

- **Modo inventario** balda a balda, y ubicaciones con jerarquía (salón → estantería → balda).
- La foto de balda sin IA y el ISBN impreso pasan a la Fase 8 (24/10/2026); aquí queda la IA para reconocer lo que el texto no basta.
- **Etiquetas QR imprimibles** para pegar en los ejemplares (D67), útiles en el modo inventario y en ludotecas: código corto aleatorio de la biblioteca, no el UUID; al mover el ejemplar se imprime otra.
- **IA como complemento de cualquier catálogo:** reconocer una portada o una caja y buscarla. Referencias: Google Lens, bookidentifier.com; probar antes el OCR local con el título y la autoría de la portada ([notas](testing/ux-escanear-y-editar.md)).

## Servicio (era la Fase 11)

Solo si llega el escenario de ludotecas, clubes o colegios.

- **Organizaciones** por encima de las bibliotecas (la biblioteca ya tiene un propietario que lo permite).
- **Panel del superadministrador** con EasyAdmin y KPI (D51, D52).
- Inicio de sesión corporativo (Google, Microsoft).
- **Web para el personal** (D53).
- Licencias comerciales de los proveedores que las exigen; protección de datos con menores.

## Queda abierto

- Salida para el administrador único que pierde su único dispositivo, **solo sin cuenta**: con la nube, un móvil nuevo recibe sus bibliotecas con su rol (D76).
- Campos personalizados por el usuario (solo si alguien los pide).

## Ideas para el futuro

No entran en ninguna fase; se guardan para no perderlas de vista ([referentes §3](research/referentes.md)).

- **El diario de desarrollo en docs.kosmotheka.com** (idea del maintainer, 18/10/2026): una sección «Diario de desarrollo» que publique `docs/` tal cual (decisiones, ROADMAP, investigación, arquitectura, planes, auditorías, histórico), copiado por un script al compilar la web, con los enlaces corregidos y `docs/` como única fuente. En español; en inglés, con el aviso de página sin traducir de Starlight, y traducir más adelante lo más leído. **Antes, una revisión de `docs/` entero** (IPs, rutas del servidor, correos, nombres reales, nada del VPS) que el maintainer ve antes de cambiar nada. Como pronto, el día de abrir el repositorio (D90).
- **Vallar un dispositivo ya retirado** (D102, 18/10/2026): cuando una persona sale por su cuenta, sus otros dispositivos se cortan sin valla, y hoy quien administra no tiene forma de ponérsela después. Una acción de quien administra que la ponga cerraría el único hueco que deja salir.
- **Mac, solo con un colaborador que se encargue** (valorado el 25/10/2026; para más adelante, no pronto). Compilarla es fácil: la CI de GitHub tiene Mac gratis para repositorios públicos y el código no tiene nada propio de Linux o Windows. Lo difícil es repartirla: sin la cuenta de desarrollador de Apple (99 $ al año, la misma que haría falta para iOS) no se firma, y macOS bloquea la app hasta que la persona va a «Privacidad y seguridad» y pulsa «Abrir igualmente», cuando no dice que está «dañada»; Homebrew ya no admite apps así. Además, nadie en el proyecto tiene un Mac para probarla (emparejar por la red local, el enlace de las invitaciones, la pantalla). **Solo se hará si aparece alguien con Mac que pague la cuenta y quiera probar y publicar cada versión**: un favor puntual no basta, es un compromiso que el maintainer no quiere pedir a nadie.
- **Quitar uno mismo sus dispositivos viejos** (D103, 25/10/2026): hoy solo quien administra puede quitar las instalaciones anteriores de alguien; quien no administra ve el aviso y se lo pide. Una regla nueva en `spec/` (como la de salir, D102) dejaría a cada persona quitar sus propios dispositivos.
- **Quitar un dispositivo de la cuenta también lo quita de las bibliotecas** (D81, pendiente desde el 02/10/2026): hoy «Sacar de mi cuenta» solo lo quita del servidor; la retirada en cada biblioteca hay que hacerla aparte en «Personas y permisos».
- **Portadas solo con wifi** (pedido por el maintainer el 24/10/2026, al decidir D82): un ajuste para que las portadas que llegan por la nube no se bajen con datos móviles. Mientras no exista, bajan siempre (reducidas, unos 50 KB cada una). Exige saber en Android si la conexión es de datos (código nativo o un plugin).
- **Añadir varios resultados de una búsqueda a la vez** (pedido por el maintainer el 11/10/2026, probando TMDB; *la selección múltiple llega con la papelera, D105, y se reutilizará aquí*): buscar «matrix» y dar de alta toda la saga de una vez, en lugar de una a una. En el móvil, manteniendo pulsado para seleccionar; en escritorio, quizá con casillas. Por pensar: qué datos de ejemplar (formato, ubicación, dueño) se aplican a todos, como hace ya Alta rápida.
- **Buscar dónde comprar lo que falta o se desea** (idea del maintainer, 13/10/2026; para después del lanzamiento): desde «Me falta», los huecos de una serie y «Lo deseo», un botón que abre el navegador con una búsqueda ya escrita. Sin ganar dinero: ni afiliados ni enlaces con comisión. Un buscador general y no tiendas concretas, porque cada tipo de obra tiene las suyas. **Un comparador de precios propio queda descartado:** son miles de tiendas, y reducirlo a una sola no interesa. Apuntes sin decidir: buscar por ISBN o código de barras cuando lo haya, que es exacto; la pestaña de compras del buscador ya compara precios sin que la app haga nada; y dejar elegir el buscador en Ajustes. La segunda mano no lleva tiendas ni plataformas propias: sale en el mismo buscador. La app no envía nada por su cuenta: solo abre el enlace cuando la persona lo pulsa.
- **Añadir ebooks desde una carpeta** (idea del maintainer, 23/10/2026): en el móvil o el ordenador, PDF, ePub y demás formatos; la persona elige la carpeta, nunca todo el dispositivo. Una fuente de datos más, sin red: una lista de lo que hay y la persona marca qué añadir, con el formato ya puesto. **No se guardan rutas** (cambian, se mueven, se borran): el fichero solo se lee para añadir, y volver a mirar la misma carpeta reconoce lo ya añadido por sus datos. Por estudiar: en Android, el selector de carpetas del sistema (acceso solo a la elegida, sin permiso de almacenamiento) y si hay plugin de Tauri; qué se lee de cada formato sin red (título, autor, ISBN) y completar con las fuentes de siempre; la portada de la primera página o la del ePub; las subcarpetas.
- **Lo mismo desde almacenamiento en la nube** (23/10/2026): Google Drive, Box, OneDrive… Cada proveedor lleva su trabajo (cuenta, permisos, su API). Si se conecta Drive, que sirva también para guardar las copias de seguridad (Fase 4, aplazado, y la copia automática de D58).
- **Recomendar libros o videojuegos según los gustos de cada uno** (feedback de un tester, 27/10/2026): «qué leer o jugar después», a partir de lo que esa persona ha leído o jugado, sus estrellas, sus favoritos y lo que desea (las marcas, D68). Sin decidir cómo: quizá con la IA cuando llegue (Fase 10, D19 y D20), o antes algo sencillo sin IA (más de la misma saga, autoría o género). Lo que haya que enviar fuera para recomendar es nuevo que sale del dispositivo: opcional, con su interruptor y contado (D91).
- **Importar la biblioteca de las tiendas de videojuegos** (Steam, Epic Games…; antes en la Fase 10, pasado aquí el 24/10/2026): por mirar qué da cada tienda; Steam tiene una API pública de la biblioteca de un perfil, otras quizá nada.
- **La dimensión social:** comentarios, préstamo entre desconocidos, compartir en redes (§3.3).
- **Encontrar cerca quién tiene una obra** (idea del maintainer, 13/10/2026; unida a la dimensión social): saber quién en tu ciudad tiene un libro o un videojuego y lo presta. Condiciones que puso:
  - **Nada activado por defecto.** Ni aparecer, ni la ubicación, ni qué obras se enseñan: cada cosa la enciende la persona.
  - **La ubicación es lo sensible** y hay que hacerlo muy bien: una zona amplia que la persona escribe (ciudad o barrio), nunca la posición del dispositivo ni una dirección.
  - **No es un negocio ni un mercado.** La app pone en contacto y ahí termina: sin precios, sin compraventa, sin comisiones. Lo que las personas acuerden después es cosa suya. Además de no querer convertirlo en negocio, es lo que lo mantiene sencillo: con dinero de por medio llegan estafas, reclamaciones y obligaciones legales que el proyecto no puede atender.
  - **Es la primera vez que la app enseñaría algo a desconocidos**: hasta ahora todo lo que se comparte va a gente invitada. Antes de diseñarlo hace falta su propio repaso de riesgos (acordado con el maintainer el 13/10/2026), con al menos esto:
    - **Qué cuenta un catálogo de quien lo tiene:** gustos, ideas, o que en casa hay niños. La persona elige qué obras enseña; nunca «toda mi biblioteca».
    - **Objetos más zona:** una lista de consolas y colecciones caras con una ubicación precisa dice qué hay en una casa. De ahí la zona amplia.
    - **El contacto:** escribir a alguien sin ver su correo ni su teléfono, y poder bloquear y denunciar desde el primer día.
    - **El servidor:** solo funciona con la nube, y cambia lo que el servidor guarda y la política de privacidad.
- **Bibliotecas públicas** que se descubren buscando y se navegan sin invitación.
- **Reservar un ejemplar prestado.**
- **Importar desde Calibre** (muy opcional).
- **«¿Qué leo ahora?».**
- **Estantería visual** con lomos.
- **Base de datos colaborativa** (futuro lejano).
- **Traducción colaborativa** (idea del maintainer, 17/10/2026): una web donde cualquiera pueda traducir la app a su idioma (francés, chino…) sin tocar el código. Hay servicios gratuitos para proyectos libres, como Weblate (alojado, con plan gratuito para software libre) o Crowdin; leen y escriben los `app/src/i18n/locales/*.json` del repositorio con *pull requests*. Antes conviene quitar los «español o inglés» escritos a mano en la app y el servidor (lista en la página «Añadir un idioma»). La comprobación de claves que faltan entre idiomas ya existe (`npm run check:i18n`, 17/10/2026).
- **Cambiar de cuenta en un dispositivo sin dejarlo como nuevo** (17/10/2026): para crear la cuenta de revisión de Google Play, el maintainer tuvo que dejar su móvil como nuevo, entrar con la otra cuenta, subir la biblioteca y volver a la suya. Hoy un dispositivo es de una cuenta; pensar si tiene sentido salir de una cuenta y entrar en otra conservando lo local, sin mezclar bibliotecas.
- **Reconocer mejor los dispositivos «sin persona»** (27/09/2026): con muchos dispositivos y sin servidor pueden juntarse varios sin persona difíciles de distinguir. Ideas: en Android, usar como nombre por defecto el de los ajustes del móvil (el mismo que ve el Bluetooth del coche) o el modelo, en vez de «Kosmotheka»; enseñar el nombre al emparejar («Te verán como…», con «Cambiar»); y mostrar en la fila cuándo apareció y cuándo se sincronizó por última vez (la fecha del último cambio ya sale desde D103, 25/10/2026). Se dejó para más adelante para no añadir código nativo de Android por un detalle.
- **Precio de compra** de cada ejemplar: fuera de la Fase 6 (28/09/2026); obligaría a elegir divisa, entre otras cosas.
- **Avisos sin Google (UnifiedPush)** (16/10/2026): quitado de la Fase 8. Solo tendría sentido si la app llegara a móviles sin Google Play (D63, D75).
- **Modelo de pago:** no se espera; la app es gratuita. Si llegara, sería un módulo aparte, fuera del repositorio público.

---

## Anexo: fases completadas

### Fase 0 — Esqueleto

El objetivo es eliminar riesgos técnicos antes de escribir funcionalidad: ver que la cadena de compilación funciona en las **tres** plataformas.

- Monorepo (D16) con licencias (D11), README en inglés y la estructura de `docs/`.
- App Tauri 2 + React + TypeScript + Vite + shadcn/ui (D15), con i18n en inglés y español (D17).
- `rusqlite` con una migración de prueba (D14).
- **Resolver antes el entorno de desarrollo en Linux** (D23) e instalar Rust, Node, Android Studio (SDK, NDK, JDK 17) y `gh`.
- Compilación y arranque en Linux y en Windows, y una **APK de depuración instalada en tu móvil**. Android es la parte más delicada de Tauri: mejor descubrir sus problemas el primer día.
- CI en GitHub Actions: lint, tests y compilación.
- **Rust que aprendes:** Cargo, *crates* y *workspaces*, estructura de un proyecto Tauri, comandos de Tauri (cómo llama la interfaz a Rust).
- **Hecho cuando:** una ventana «Hello, library» que lee un dato de SQLite en las tres plataformas, y la CI en verde.

**Estado (24/09/2026):**
- [x] Entorno en Distrobox (D23), documentado en `development/setup.md`.
- [x] Monorepo con *workspace* de Cargo, licencia AGPL, README y `AGENTS.md`.
- [x] Tauri 2 + React + TypeScript + Vite + Tailwind + shadcn/ui, con i18n en inglés y español y modo oscuro según el sistema.
- [x] `rusqlite` con migraciones y un comando que cuenta los arranques. Tests de Rust, Clippy y ESLint en verde.
- [x] App de escritorio funcionando en Linux.
- [x] APK de depuración compilado.
- [x] APK instalado y funcionando en un móvil real (moto g84 5G, Android 15).
- [x] Repo privado en GitHub y CI en verde: lint, tests y compilación en Linux y Windows.
- [x] Probar en Windows a mano (24/10/2026, con el instalador de la 0.4.0).

### Fase 1 — Catálogo en el escritorio (modo local)

- *Crate* de dominio (`domain`), separado de Tauri: ediciones, ejemplares, ubicaciones, formatos (D08).
- **Registro de operaciones desde el principio**: toda escritura es una operación con UUID v7, identificador de dispositivo y marca HLC (D05, D13). Todavía no se sincroniza, pero así el formato ya queda probado.
- Primera versión de la especificación de operaciones en `spec/`, con sus casos de conformidad (D06).
- Alta manual; búsqueda por ISBN en Google Books y Open Library detrás de un «proveedor de metadatos» (D18); portadas; enlaces a las fichas.
- Campo de ISBN que acepta «número + Intro» y un modo ráfaga en el escritorio: sirve para teclear rápido y, de paso, **soporta cualquier lector de códigos USB** (D19, vía 2). Se prueba tecleando, sin comprar nada.
- Listado, búsqueda y filtros.
- **Historial** a partir del registro de operaciones.
- **Exportación e importación** en JSON y CSV: copia de seguridad y garantía de que el usuario no queda atado a la app.
- **Rust que aprendes:** *ownership* y *borrowing*, `Result` y el manejo de errores, *traits* (el proveedor de metadatos), *serde*, HTTP con `reqwest`, tests.
- **Hecho cuando:** catalogo mis libros en el escritorio sin servidor. Es la primera versión útil del modo local open source.

**Hitos** (cada uno se puede ver y probar):

| Hito | Qué se construye | Qué se ve al terminar |
|---|---|---|
| 1.1 Dominio y alta manual | *Crate* `domain`; esquema obra/edición/ejemplar (D24); alta manual y listado | Doy de alta un libro a mano y aparece en la lista |
| 1.2 Registro de operaciones | Toda escritura pasa a ser una operación (UUID v7, dispositivo, HLC); especificación en `spec/` y primeros casos de conformidad | Lo mismo, pero cada cambio queda registrado; historial de un libro |
| 1.2b Editar y borrar | Editar la ficha y los autores; añadir, editar y borrar ejemplares; borrar libros | Corrijo lo que tecleé mal y quito lo que ya no está |
| 1.3 Búsqueda por ISBN | Proveedores de Google Books y Open Library detrás de un *trait*; portadas guardadas en local | Tecleo un ISBN y se rellena la ficha con su portada |
| 1.4 Modo ráfaga | «ISBN + Intro» encadenado; sirve para lectores USB | Doy de alta una pila de libros seguidos |
| 1.5 Buscar y filtrar | Texto completo con FTS5; filtros por formato, ubicación y propietario | Encuentro cualquier libro al instante |
| 1.6 Exportar e importar | JSON completo (copia de seguridad) y CSV | Saco y recupero mis datos |

**Estado:**
- [x] 1.1 Dominio y alta manual. *Crate* `domain` (ISBN con dígito de control y paso de ISBN-10 a ISBN-13, validación que devuelve todos los errores a la vez), esquema obra/edición/ejemplar, alta manual con varios autores y listado. Un ISBN repetido añade un ejemplar a la edición existente.
- [x] 1.2 Registro de operaciones. Operaciones como cambios de entidad con etiqueta de intención (D25), reloj HLC, identificador de dispositivo, registro `operations` aplicado en la misma transacción, especificación en `spec/` (JSON Schema y 18 casos de conformidad, licencia MIT) e historial de cada libro. Detalles en [architecture/operations.md](architecture/operations.md).
- [x] 1.2b Editar y borrar (añadido al plan el 25/09/2026). Ficha del libro con pestañas; al editar, cada operación solo lleva los campos que han cambiado, y editar sin cambios no registra nada. Borrar un libro elimina la edición, sus ejemplares y, si era la única edición, la obra; autores y propietarios se conservan.
- [x] 1.3 Búsqueda por ISBN. Open Library y Google Books a la vez (D26), con clave de Google opcional en Ajustes; los fallos de un proveedor son avisos. Portadas descargadas y guardadas por hash (D27) y mostradas en la tabla y la ficha; enlaces a las fichas externas. Pruebas reales contra los servicios con `cargo test -p kosmotheka -- --ignored live_`.
- [x] 1.4 Alta rápida. Cola de ISBN con datos de ejemplar fijados por sesión; guarda lo encontrado al momento, no duplica lo que ya existe y deja pendiente lo no encontrado, con un campo para el título (D28). Funciona con teclado y con lectores de códigos USB.
- [x] 1.5 Buscar y filtrar. Búsqueda de texto completo (FTS5) sin acentos, por prefijos, por editorial y por ISBN en cualquier formato; filtros por formato, propietario y ubicación; editoriales como catálogo (D29); autocompletado de autores, editoriales, propietarios y ubicaciones. Las ubicaciones siguen siendo texto libre: la jerarquía salón → estantería → balda queda para más adelante.
- [x] 1.6 Exportar e importar. Copia de seguridad en ZIP (datos, portadas e historial) que se restaura sobre un catálogo vacío como una sola operación; CSV de una fila por ejemplar, exportable e importable con informe de filas rechazadas (D30).

**Mejoras pedidas tras probar el 1.1** (se harán sin prisa, junto al hito que las toque):
- [x] Autocompletar autores al escribir, a partir de los ya catalogados (1.5).
- [x] Editoriales como catálogo propio, con autocompletado (1.5).
- [x] Rellenar datos y autores consultando catálogos online (Google Books, Open Library) (1.3).

### Fase 2 — Móvil y sincronización local

- APK Android con escáner de ISBN.
- **Escáner en ráfaga** para la carga inicial (D19, vía 1).
- **«¿Lo tengo ya?»**: escanear y ver al momento si lo tenemos, de quién es y en qué formato.
- **Lista de deseos básica**: «no lo tengo → a deseos», desde la misma pantalla.
- Emparejamiento por QR y sincronización por la red local (D13):
  - **v1:** copia completa del escritorio al móvil.
  - **v2:** en los dos sentidos, por operaciones (HLC, el último en escribir gana campo a campo, lápidas), con descubrimiento por mDNS al llegar a casa.
- **Rust que aprendes:** red (TCP y TLS con una clave fijada por el QR), concurrencia, plugins de Tauri en móvil.
- **Hecho cuando:** en una tienda sin cobertura, escaneo un libro y sé si ya lo tengo; al volver a casa, todo se sincroniza.

**Hitos** (diseño en [architecture/sync.md](architecture/sync.md)):

| Hito | Qué se construye | Quién lo prueba |
|---|---|---|
| 2.0 Motor de sincronización | Operaciones replicables y operación inicial (D31); aplicar operaciones recibidas campo a campo, con lápidas (D32) y duplicados (D33); vector de versiones | Tests que simulan dos y tres dispositivos |
| 2.1 Sincronización por la red local | Servidor HTTPS en el escritorio, certificado fijado, emparejamiento con código (D34) | Dos instancias de la app en el mismo equipo |
| 2.2 Interfaz móvil y escáner | Pantallas adaptadas al móvil, escáner de ISBN con la cámara, «¿lo tengo ya?», lista de deseos básica | En el móvil |
| 2.3 Móvil emparejado | Emparejar escaneando el QR del escritorio; reencontrar al otro dispositivo en la wifi de casa (D37) | En el móvil |

**Estado:**
- [x] 2.0 Motor de sincronización. Operaciones replicables con versión de esquema; operación inicial `sync.baseline` por dispositivo; vector de versiones; aplicación de operaciones recibidas campo a campo, con lápidas y puntos de restauración (*savepoints*) para saltar cambios imposibles sin romper la sincronización; duplicados permitidos; filtros y sugerencias por nombre. 12 tests simulan dos y tres dispositivos y comprueban que acaban con el mismo estado.
- [x] 2.1 Sincronización por la red local. Servidor HTTPS (axum, rustls con ring) que escucha solo cuando hace falta; certificado propio fijado por la huella del código; emparejamiento con secreto de un solo uso; sincronización en los dos sentidos; diálogo «Dispositivos» con código en texto y QR; sincronización automática al abrir la app. Los tests emparejan y sincronizan por TLS real.
- [x] 2.2 Interfaz móvil y escáner. «¿Lo tengo ya?» consultando solo la base de datos local (funciona sin cobertura), con escáner de cámara en el móvil (D35) y búsqueda online opcional; lista de deseos sincronizada (D36) con «Comprado: añadir al catálogo»; vista en tarjetas y cabecera compacta en pantallas estrechas. Compila para Android con permiso de cámara; falta probarlo en el móvil.
- [x] 2.3 Móvil emparejado. Emparejar escaneando el QR con la cámara; sincronización al abrir la app y al volver a ella; reencontrar al otro dispositivo en la subred si cambió de dirección (D37, en lugar de mDNS). **Fase 2 completa en código**; pendiente de probar en el móvil (`docs/testing/fase-2.md`).

### Fase 3 — Diseño del nuevo modelo ✅

Cerrada el 26/09/2026.


Las pruebas a mano de las fases 1 y 2 se aplazan (decisión del 25/09/2026): la app va a cambiar mucho en las fases 4 a 6 y probar ahora sería trabajo perdido. Se probará la app rehecha, en Android y en Windows (`testing/`).

- **Rehacer el brief de diseño** con el nuevo modelo: bibliotecas, personas y roles, peticiones, tipos de catálogo, series, «lo tengo / me falta / lo deseo», cuenta y nube, ayuda, y los patrones de Android.
- Trabajarlo con Claude Design: pantallas del móvil y del escritorio que guíen las fases 4 a 7.
- **Hecho cuando:** hay un diseño aprobado de la navegación y de las pantallas principales del nuevo modelo.

**Estado:**
- [x] Brief nuevo y pantallas de Claude Design descargadas en `design/screens/` (25/09/2026).
- [x] La app sigue el diseño con los datos de hoy (26/09/2026): tokens, navegación (barra inferior, menú lateral, selector de biblioteca, barra lateral y superior en escritorio, botón atrás de Android), catálogo, «¿Lo tengo?» como sección, «Me falta», ficha a pantalla completa en el móvil y en panel en escritorio, y alta a pantalla completa en el móvil. Se puede ver en el navegador con datos de ejemplo: `npm run dev` y abrir `http://localhost:1420/?mock` (añade `&mobile` para simular el móvil).
- [x] Ajustes, Compartir, Alta rápida y Copias de seguridad con el mismo patrón; Copias con su propia entrada en el menú; sección de Ayuda con sus primeros temas.
- Lo que depende del modelo nuevo se hace en su fase, y sus pantallas se piden a Claude Design al empezarla: varias bibliotecas (fase 4); compartir con persona y rol, personas y permisos, peticiones y la campanita (fase 5); tipos, series, «lo deseo» y el alta con búsqueda por título (fase 6); cuenta y nube (fase 7).

### Fase 4 — Bibliotecas ✅

La pieza que se nos escapó: la biblioteca es lo que se comparte, se sincroniza y tiene permisos.

- Entidad **biblioteca** en la misma base de datos, con `library_id` en todas las tablas y clave `(library_id, id)`, como en el servidor.
- Cada biblioteca tiene lo suyo (obras, ediciones, ejemplares, miembros), aunque el mismo libro esté en varias.
- **Las operaciones pertenecen a una biblioteca**: cambia el formato en `spec/` y en `crates/domain`, con casos de conformidad nuevos.
- **Vector de versiones por biblioteca.**
- **Compartir biblioteca a biblioteca:** al emparejar, se elige qué bibliotecas van a cada dispositivo; nada sale sin decirlo.
- **Interfaz:** una biblioteca a la vez con selector; el buscador y «¿Lo tengo?» miran en todas.
- **Mover un libro** a otra biblioteca (ids nuevos, la app recuerda de dónde vino).
- **Copias:** completas y por biblioteca; exportar a Google Drive muy fácil y a la vista.
- **Migración con continuidad** (D46): los datos pasan a una biblioteca con el mismo id en todos los dispositivos, y los ya emparejados siguen sincronizando.
- **Rust que aprendes:** migraciones de datos, rediseño de un protocolo con tests que simulan dispositivos.
- **Hecho cuando:** tengo en el portátil mi biblioteca de rol y la familiar, y el móvil de mi pareja recibe solo la familiar.

**Estado:**
- [x] Borrador de los casos de conformidad de las operaciones con biblioteca: 13 casos en `spec/conformance/draft/library-scope.json` y las reglas en `spec/README.md` (sobre `library`, entidad `library`, códigos `invalid_library` y `other_library`). Revisado el 26/09/2026: el campo `library` y la biblioteca con solo nombre, aceptados; borrar y abandonar en [D65](DECISIONS.md). Queda por valorar mostrar quién creó cada biblioteca.
- [x] Casos de fusión por biblioteca: 8 casos en `spec/conformance/library-merge.json` (misma id en dos bibliotecas, lápidas y versiones que no cruzan, borrar la biblioteca). Plan de la fase en [historico/plan-fase-4.md](historico/plan-fase-4.md).
- [x] Esquema JSON, Rust (`crates/domain`) y PHP con el nuevo formato; los casos de validación pasan de `draft/` a `conformance/` (26/09/2026). Los de fusión siguen en `draft/` hasta el hito 4.3.
- [x] Tablas con `library_id`, migración y vector de versiones por biblioteca (26/09/2026). La migración deja antes una copia de la base de datos.
- [x] Compartir por biblioteca al emparejar, cambiarlo después y retirar el acceso (D71).
- [x] Interfaz: selector, nueva biblioteca, ajustes, borrar con copia, salir, «en todas», mover un libro.
- [x] Copias completas y por biblioteca (formato versión 3, D30).
- [x] Fase cerrada por el maintainer el 01/10/2026. Las pruebas en pantalla de [testing/fase-4.md](testing/fase-4.md) se hacen junto con las de las fases 5 y 6.
- Guardar la copia en Google Drive desde el móvil (en Android el diálogo de ficheros devuelve rutas `content://`, ver D30): aplazado el 28/09/2026, puede llevar trabajo.

### Fase 5 — Personas, roles y peticiones

Los mismos roles con cuenta y sin ella; sin servidor, los garantizan los propios dispositivos.

- **El miembro es la persona:** los dispositivos se asocian a un miembro al compartir («el móvil de Hugo» es de Hugo).
- **Roles:** administrador, editor y lector. Nadie da más de lo que tiene; **compartir es un permiso aparte**; puede haber varios administradores.
- **Peticiones:** el lector pide añadir o borrar; los administradores aceptan o rechazan.
- **Marcas por persona** (D68, adelantadas de la Fase 6): estado (pendiente, en curso, terminado o abandonado, con fecha y sin progreso), valoración y favorito. Cada persona marca lo suyo, también quien solo lee.
- **Firmas:** cada dispositivo firma sus operaciones (Ed25519) y los demás las comprueban.
- **Cada dispositivo comprueba lo que recibe:** lo que no está permitido pasa a petición, y todos llegan al mismo resultado aunque les lleguen las cosas en distinto orden. Casos de conformidad compartidos en `spec/`.
- **Recuperación:** revocar un dispositivo perdido desde otro administrador; para el administrador único, una salida por decidir (código de recuperación u otra).
- **Rust que aprendes:** criptografía con claves públicas, diseño de un motor que converge.
- **Hecho cuando:** mi hijo ve la biblioteca familiar y pide añadir un libro; yo lo apruebo desde el portátil; mi pareja edita sin pedir nada.

**Estado:**
- [x] Plan de la fase con hitos, propuestas técnicas y preguntas: [historico/plan-fase-5.md](historico/plan-fase-5.md) (27/09/2026).
- [x] 5.1 Firmas: cada dispositivo firma sus operaciones y los demás las comprueban, también a través de otro dispositivo (27/09/2026).
- [x] 5.2 a 5.4, sin interfaz: roles y de quién es cada dispositivo; cada dispositivo comprueba lo que recibe y lo que escribe, y lo no permitido queda como petición (D73, 27/09/2026).
- [x] 5.5 Peticiones, sin interfaz: pedir, aceptar y rechazar, también desde otro dispositivo (27/09/2026).
- [x] 5.6 Dispositivo perdido, sin interfaz: quitarlo de todas las bibliotecas, aviso de administrador único y duplicar como nueva (D58, 27/09/2026).
- [x] 5.7 Interfaz: personas y permisos, peticiones con campanita, pedir en lugar de hacer, de quién es cada dispositivo y emparejar con persona y rol (27/09/2026). Lista de pruebas en pantalla: [testing/fase-5.md](testing/fase-5.md).
- [x] 5.8 Marcas por persona (D68, adelantadas de la Fase 6): estado con fecha, valoración y favorito; cada persona marca lo suyo y ve lo de los demás (28/09/2026).
- [x] Fase cerrada por el maintainer el 28/09/2026. El plan pasa a [historico/plan-fase-5.md](historico/plan-fase-5.md).

### Fase 6 — Catálogo general ✅

Deja de estar centrado en libros.

- **Tipos:** libros (incluidos rol, PDF y ebooks), cómics, juegos de mesa, películas y series, videojuegos, música (vinilo, CD, casete y digital), y **«Otro»** para todo lo demás (sellos, monedas, Playmobil) con los campos comunes y sin proveedores. Orden propuesto: libros y «Otro» primero, después juegos de mesa y música (tienen proveedores sin clave que buscan por código de barras), películas y series, videojuegos y cómics.
- **Formatos por tipo**, físicos y digitales (DVD, Blu-ray, cartucho, Steam, Epic, Kindle…); lo digital no tiene estantería.
- **El alta empieza por buscar o escanear, no por el ISBN.** Búsqueda por título en los proveedores; alta a mano siempre posible, sin buscar nada.
- **Proveedores sin clave** para la app sin nube: Open Library, Inventaire, Wikidata, GameUPC; Google Books con clave propia opcional. Aviso y ayuda cuando un proveedor necesita la nube ([proveedores](research/proveedores.md)).
- **Series:** agrupan obras con orden o sin él; una obra puede estar en varias; relación «necesita» (expansiones, suplementos).
- **Tres estados:** lo tengo (por defecto), me falta (su propia vista, y los huecos en cada serie) y lo deseo (marca para regalos). Sustituye a la lista de deseos actual.
- **Marcas por persona** (D68): llegan en la Fase 5 (hito 5.8); aquí, «en curso» pasa a llamarse leyendo, jugando o viendo según el tipo, y los filtros por tipo.
- **Géneros, temáticas y etiquetas.**
- **Hecho cuando:** tengo mis juegos de rol en papel y en PDF, una saga con los tomos que me faltan, y los juegos de mesa y las películas de la familia.

**Estado:** hecha el 01/10/2026. Plan, decisiones y detalle de cada hito en [historico/plan-fase-6.md](historico/plan-fase-6.md); pruebas en pantalla en [testing/fase-6.md](testing/fase-6.md).
- [x] 6.1 Tipos y formatos: ocho tipos, formatos de cada uno, papeles de las personas, datos propios por tipo, código de barras y notas.
- [x] 6.2 Tipos en la interfaz: «¿Qué es?», un formulario por tipo, ficha de cada tipo, portadas con su forma, estados según el tipo y cambio de tipo con aviso. La plataforma del videojuego y las temporadas de una serie van en el ejemplar (D60, cambio del 29/09).
- [x] 6.3 El alta empieza por buscar: título o código escaneado, resultados con su fuente, «¿Qué es?» para un código sin tipo y «Añadir a mano» siempre a la vista.
- [x] 6.4 Proveedores sin clave (Open Library, Inventaire, Wikidata, MusicBrainz y Cover Art Archive), Ajustes › Proveedores de datos con fuentes que se apagan y clave propia para cualquiera que la pida (Google Books, GameUPC).
- [x] 6.5 Me falta (una obra sin ejemplares) y «Lo deseo» (una marca de cada persona); fuera la lista de deseos de D36.
- [x] 6.6 Series con orden o sin él, huecos, y la relación «necesita».
- [x] 6.7 Géneros (la lista de Design, cerrada por tipo) y etiquetas de cada biblioteca, con filtros y gestión.

Lo que quedó por pulir, en «Tras el lanzamiento» desde el 24/10/2026.

### Fase 7 — La nube ✅

La nube es un dispositivo más, siempre encendido, con los mismos roles.

- **Plan de la fase:** [historico/fase-7.md](historico/fase-7.md), con hitos, propuestas y preguntas (01/10/2026). La «Batería de acceso», que sigue viva, en [architecture/bateria-de-acceso.md](architecture/bateria-de-acceso.md).
- **Hecho: 7.0 Esqueleto del servidor** (Symfony 8.1, PHP 8.5, PostgreSQL 18, Docker propio, calidad, validación de operaciones en PHP con los casos de `spec/`, CI). Guía: [development/server.md](development/server.md).
- **Hecho: 7.2 Sincronizar con la nube** (04/10/2026): bibliotecas de la nube con id propio y tabla de acceso (D84), `pull` y `push`, subir una biblioteca con su historial, cadena de operaciones (D87) y copias cifradas sin `age` (D86).
- **Hecho: 7.4 El servidor aplica y juzga** (10/10/2026): catálogo de cada biblioteca en PostgreSQL (D92), fusión y permisos en PHP con los mismos casos de `spec/` que la app, `push` que juzga lo que guarda, enlazar como paso propio (D93) y el sello, que impide antedatar operaciones a antes de la activación de los roles (D94).
- **Hecho: roles obligatorios desde que se crea la biblioteca (D97, 16/10/2026):** cada biblioteca nace fundada por una clave, con su administrador; el sello de D94 desaparece; la bienvenida pide el nombre. Detalle en [fase-7.md](historico/fase-7.md).
- **Hecho: en producción (18/10/2026)** en api.kosmotheka.app, con copias automáticas diarias y la restauración probada; registro abierto a todos desde el 23/10/2026.
- **Hecho: GameUPC (7.8, 23/10/2026)**: juegos de mesa por su código de barras a través del servidor, con la clave del servidor; en producción.
- **Hecho: las portadas también viajan por la nube (D82, 24/10/2026)**, con límites por biblioteca, por cuenta y para todo el servidor.
- **Registro con email** y código en la app, o con Google (D77); recuperación con código. Segundo factor opcional y desbloqueo con biometría (D78). La app entra en el servidor oficial o en otro.
- **La cuenta en la biblioteca** (D76): se sube biblioteca a biblioteca; la cuenta se enlaza sola con su persona, y un móvil nuevo recibe sus bibliotecas con su rol.
- Subir una biblioteca a la nube sin perder nada, historial incluido.
- **Enlace para invitar a una biblioteca**, además del QR (D43, D67).
- **Acceso seguro antes de sincronizar** (hito 7.A, auditoría del 03/10/2026): arreglar dos fallos de la red local (SEG-010, SEG-011) y una batería de tests de casos hostiles, que es la primera línea de defensa.
- **Sincronizar a distancia** con los mismos roles y peticiones; la nube juzga como un dispositivo más (D73) y la red local sigue funcionando a la vez (D39). La nube decide quién recibe qué con su propio id de biblioteca y una tabla de acceso, nunca con un id que llegue del cliente (D84).
- **Avisos al momento** con la app abierta (Mercure, D75), en lugar de preguntar cada cierto tiempo.
- **Proveedores con clave** (BoardGameGeek, TMDB, IGDB o RAWG, Comic Vine) a través del servidor, que pone las claves; se activan solos al conectarse. *Sexta parte (17/10/2026): juegos de mesa con BoardGameGeek y libros de rol con RPGGeek, solo por el servidor; probado con el servicio real, sin ver en pantalla.* *Tercera parte (11/10/2026): videojuegos con RAWG.* *Primera parte hecha en 7.8 (11/10/2026): Google Books por ISBN a través del servidor, con caché sin saber quién preguntó y límites; ver [cloud.md](architecture/cloud.md#buscar-libros-a-través-del-servidor-78-d83). Segunda parte hecha el mismo día: TMDB (películas y series) por título, con la atribución en Proveedores. Tercera parte el mismo día: RAWG (videojuegos) por título, con atribución con enlace. Quedan BoardGameGeek e IGDB. Cuarta parte: clave propia para TMDB y RAWG (la app llama directo al proveedor), «Todas» en Proveedores y «Créditos». Quinta parte (12/10/2026): Comic Vine (cómics), por el servidor y con clave propia.*
- Límites de peticiones y cuentas sin confirmar que caducan.
- **Dar un dispositivo a otra persona** (D81): «Dejar este dispositivo a otra persona» borra sus bibliotecas y crea una identidad nueva, también sin cuenta; un dispositivo quitado desde otro hace lo mismo y pierde el acceso a las bibliotecas.
- **Registro de actividad** (D66): quién borró o creó una biblioteca, echó a alguien o cambió un rol, cuándo (hora del servidor) y desde dónde (IP y app), que sobrevive a lo borrado; con su plazo de conservación en la política de privacidad. *Servidor hecho en 7.7 (11/10/2026, pendiente de revisión): tabla `activity_log`, purga al año, consulta por consola; ver [cloud.md](architecture/cloud.md#el-registro-de-actividad-77-d66).*
- **Producción:** nginx + PHP-FPM + PostgreSQL en el VPS; guía para quien monte el suyo, con dos caminos (D48, 16/10/2026): sin Docker, como el servidor oficial, con sus requisitos; y con Docker, con el `Dockerfile` y un `docker-compose` de producción.
- Se reutiliza del [plan anterior del servidor](historico/plan-servidor-2026-09.md) lo que sigue valiendo: D41, D42, D43, D48, D49 y D50 (D47 quedó reemplazada por D73).
- **Para cerrarla** (repasado con el maintainer el 24/10/2026): solo **la prueba que la cierra**, compartir una biblioteca por la nube con alguien de otra ciudad (con uno de los testers). Las pruebas en pantalla y la segunda revisión del servidor son trabajo atrasado del maintainer y se siguen en su lista, no aquí; la sesión de seguridad y Mercure en producción salen de la fase (ver «Tras el lanzamiento»). Lista original en [fase-7.md](historico/fase-7.md#para-cerrar-la-fase-7).
- **Hecho cuando:** un amigo de otra ciudad y yo compartimos una biblioteca a través de la nube.
- **Cerrada el 25/10/2026** con la 0.6.0: una biblioteca compartida por la nube con una invitación a una persona sin cuenta (creó la cuenta y aceptó en cuatro toques; el enlace del correo abrió la app solo, lo que pedía 7.6.4), simulada con un segundo móvil del maintainer con otra cuenta; los libros y su portada llegaron en unos segundos. Las pruebas en pantalla que quedan y la segunda revisión del servidor siguen en las notas del maintainer.
