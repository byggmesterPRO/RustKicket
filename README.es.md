<div align="center">

# RustKicket

**Un cliente de escritorio para Kick en Windows: ligero, rápido y respetuoso con tu privacidad.**

[English](README.md) · [Türkçe](README.tr.md) · **Español** · [Português](README.pt.md) · [Русский](README.ru.md) · [العربية](README.ar.md)

![Plataforma](https://img.shields.io/badge/plataforma-Windows%2010%20%7C%2011-0078D6?logo=windows)
![Lenguaje](https://img.shields.io/badge/lenguaje-Rust-B7410E?logo=rust)
![Licencia](https://img.shields.io/badge/licencia-MIT-green)
![Telemetría](https://img.shields.io/badge/telemetr%C3%ADa-ninguna-brightgreen)

[Características](#características) · [Instalación](#instalación) · [Opciones de cuenta](#opciones-de-cuenta-opcional) ·
[Privacidad y seguridad](#privacidad-y-seguridad) · [Compilar](#compilar-desde-el-código-fuente)

</div>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/gorseller/vitrin-koyu.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/gorseller/vitrin-acik.png">
  <img alt="RustKicket: un cliente de escritorio para Kick ligero, rápido y respetuoso con tu privacidad. Sin cuenta, sin telemetría, 100 % Rust, código abierto." src="docs/gorseller/vitrin-koyu.png" width="100%">
</picture>

> [!NOTE]
> RustKicket es un proyecto independiente. No es un producto oficial de Kick ni está afiliado a Kick.

## ¿Por qué RustKicket?

- **No necesitas cuenta.** Abre un directo y míralo. Nunca es obligatorio registrarse, iniciar sesión ni configurar nada.
- **Ligero.** Escrito íntegramente en Rust; la app principal no ejecuta ningún motor de navegador.
- **Sin anuncios ni telemetría.** La app solo se comunica con los servidores de Kick (y con GitHub para la comprobación opcional de actualizaciones), y cada ejecución de las pruebas lo comprueba automáticamente.
- **Tu contraseña nunca entra en la app.** Si decides iniciar sesión, lo haces en la propia página de Kick, en una ventana aparte.

## Características

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/gorseller/ozellikler-koyu.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/gorseller/ozellikler-acik.png">
  <img alt="Características: explorar, ver, leer el chat, favoritos locales, temas y seis idiomas funcionan sin cuenta; enviar mensajes y la lista de seguidos de Kick requieren un inicio de sesión opcional." src="docs/gorseller/ozellikler-koyu.png" width="100%">
</picture>

| Área | Qué incluye | ¿Requiere cuenta? |
|---|---|---|
| **Explorar** | Directos y categorías, búsqueda de canales, filtro de idioma, orden, vista previa en directo en las tarjetas | No |
| **Ver** | Selección de calidad, modo cine, pantalla completa, modo Estable / Baja latencia, modo solo audio | No |
| **Leer el chat** | Insignias, emotes, reglas del chat; al cerrar el chat se desconecta por completo | No |
| **Favoritos locales** | Guarda canales con el botón de estrella; la lista se guarda solo en este equipo | No |
| **Escribir en el chat** | Chatea con tu cuenta de Kick | Sí ([opcional](#opciones-de-cuenta-opcional)) |
| **Lista de seguidos de Kick** | Los canales que sigues en Kick y su estado en directo; seguir / dejar de seguir con el propio botón de Kick | Sí ([opcional](#opciones-de-cuenta-opcional)) |
| **Apariencia** | Tres temas (Negro AMOLED, Oscuro, Claro), tamaño de la interfaz del 70 al 130 % | No |
| **Idiomas** | English, Türkçe, Español, Português, Русский, العربية | No |

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/gorseller/temalar-koyu.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/gorseller/temalar-acik.png">
  <img alt="Temas e idiomas: temas Negro AMOLED, Oscuro y Claro, tamaño de la interfaz del 70 al 130 %, seis idiomas." src="docs/gorseller/temalar-koyu.png" width="100%">
</picture>

## Instalación

**Requisitos:** Windows 10 u 11 (64 bits). Para iniciar sesión con una cuenta de Kick también se necesita Microsoft
Edge WebView2, que viene preinstalado en Windows 11.

1. Descarga `RustKicket-<versión>-windows-x64.zip` desde la página de [Releases](../../releases).
2. Descomprime el zip en cualquier carpeta.
3. Ejecuta `rustkicket.exe`.

No hay instalador. Los componentes de GStreamer necesarios para el vídeo vienen incluidos en el paquete. Para
desinstalar, basta con borrar la carpeta. Si también quieres eliminar tus datos personales, consulta
[¿Dónde se guardan los datos?](#dónde-se-guardan-los-datos)

## Opciones de cuenta (opcional)

RustKicket tiene tres niveles de uso. El predeterminado no necesita cuenta; los otros dos son totalmente opcionales y
se pueden activar o desactivar en cualquier momento.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/gorseller/hesap-koyu.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/gorseller/hesap-acik.png">
  <img alt="Opciones de cuenta: invitado (predeterminado), cuenta de Kick (opcional) y tu propia app de desarrollador (avanzado), además de cómo funciona el inicio de sesión de Kick en una ventana aparte." src="docs/gorseller/hesap-koyu.png" width="100%">
</picture>

### 1. Sin cuenta (predeterminado)

No hay nada que configurar. Explorar, buscar, ver, leer el chat, los favoritos locales y todos los ajustes funcionan
sin cuenta. En este nivel no se guarda ningún dato de sesión en tu equipo.

### 2. Iniciar sesión con tu cuenta de Kick

**Qué añade:** escribir en el chat, tu lista de seguidos de Kick, seguir / dejar de seguir en Kick.

**Cómo funciona:**

- Al pulsar **Iniciar sesión con tu cuenta de Kick**, la página de inicio de sesión real de Kick se abre en una
  ventana aparte. Escribes tu contraseña y tu código de verificación en dos pasos directamente en Kick.
- Una vez iniciada la sesión, esa ventana y el proceso de navegador que la acompaña se cierran por completo.
- La app solo recibe la clave de sesión que Kick emite tras iniciar sesión. Se guarda cifrada en el Administrador de
  credenciales de Windows.
- Al **Cerrar sesión**, se eliminan la clave de sesión, las cookies de la ventana de inicio de sesión y la copia local
  de tu lista de seguidos.

### 3. Tu propia app de desarrollador (avanzado)

La mayoría de los usuarios no lo necesita. Si has creado tu propia app de desarrollador en Kick, puedes introducir sus
datos para cargar las listas desde la API oficial de Kick e iniciar sesión mediante OAuth oficial.

1. Crea una app de desarrollador en Kick y usa esta URL de redirección:
   `http://localhost:53682/callback`
2. En RustKicket, abre **Ajustes → Cuenta**, despliega la sección **Avanzado** e introduce tu **Client ID** y tu
   **Client Secret**.

| Detalle | Valor |
|---|---|
| Método de inicio de sesión | OAuth 2.1 (Authorization Code + PKCE) |
| Permisos solicitados | `user:read`, `chat:write` |
| Client Secret | Se guarda en el Administrador de credenciales de Windows; nunca se escribe en el archivo de ajustes ni en los registros |
| Token de acceso | Solo en memoria; el token de actualización se guarda en el Administrador de credenciales |

Puedes eliminar estos datos en cualquier momento desde **Ajustes → Cuenta**; la app vuelve a funcionar sin cuenta.

## Privacidad y seguridad

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/gorseller/gizlilik-koyu.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/gorseller/gizlilik-acik.png">
  <img alt="Privacidad y seguridad: RustKicket solo se conecta a los servidores de Kick, sin analíticas, anuncios, informes de errores ni rastreadores, y las pruebas de privacidad lo comprueban en cada ejecución." src="docs/gorseller/gizlilik-koyu.png" width="100%">
</picture>

- **Sin telemetría.** Sin analíticas, informes de errores, anuncios ni código de seguimiento. Cada ejecución de
  `cargo test` revisa las dependencias y todas las direcciones de red del código fuente
  ([app/tests/gizlilik.rs](app/tests/gizlilik.rs)).
- **Solo Kick.** La app solo se conecta a los servidores de Kick (incluidos sus servidores de vídeo e imágenes). La única excepción es la comprobación de actualizaciones: pide a GitHub el número y las notas de la última versión, no envía nada sobre ti, se ejecuta como mucho una vez al día y se puede desactivar en Ajustes → Acerca de.
- **Sin contraseñas.** El inicio de sesión se hace en la propia página de Kick, en un proceso aparte.
- **Los secretos están protegidos.** Las claves de sesión y el Client Secret se guardan solo en el Administrador de
  credenciales de Windows; nunca se escriben en el archivo de ajustes, los registros ni los mensajes de error.
- **Se respetan las protecciones de acceso.** No se intenta eludir las protecciones contra bots ni de acceso de Kick
  (Cloudflare, Kasada). Las acciones protegidas se realizan en la propia página de Kick.
- **Sin claves incrustadas.** El código fuente no contiene claves de API. Los datos de tu propia app de desarrollador
  se quedan en tu equipo.

Si encuentras un problema de seguridad, comunícalo en privado al propietario del repositorio en lugar de abrir una
incidencia (issue) pública.

### ¿Dónde se guardan los datos?

| Ubicación | Contenido |
|---|---|
| `%APPDATA%\RustKicket` | Ajustes y base de datos local (favoritos, copia local de la lista de seguidos) |
| `%APPDATA%\RustKicket\gunlukler` | Registros (últimos 7 días) y `cokme.log` (registro de fallos) |
| `%LOCALAPPDATA%\RustKicket` | Caché de imágenes (hasta 40 MB) |
| Administrador de credenciales de Windows | Entradas llamadas `RustKicket/…`: clave de sesión, Client Secret (solo si se usa) |

> [!TIP]
> Puedes adjuntar un archivo de registro al informar de un error. Revísalo antes de compartirlo: contiene los nombres
> de los canales que has visto.

### Configuración avanzada

Algunas direcciones internas del sitio web de Kick pueden cambiar sin previo aviso. Si ocurre, se pueden actualizar sin
recompilar la app mediante un archivo `%APPDATA%\RustKicket\uclar.json`. El archivo es opcional; solo hay que escribir
los campos que cambian, y las direcciones ajenas a Kick se ignoran:

```json
{ "mesaj_gonder": "/api/v3/messages/send/{oda}" }
```

## Compilar desde el código fuente

**Requisitos:** Rust (MSVC), Visual Studio Build Tools (C++) y los archivos de desarrollo de GStreamer.
Este script instala lo que falte:

```powershell
.\araclar\gelistirme-ortami-kur.ps1
```

| Comando | Qué hace |
|---|---|
| `cargo run` | Ejecuta la versión de desarrollo |
| `cargo test` | Pruebas unitarias y comprobación de privacidad |
| `cargo build --release` | `target\release\rustkicket.exe` |
| `cargo build --release --no-default-features` | Versión sin vídeo (no necesita GStreamer) |
| `.\araclar\derle.ps1 -Test -Paket` | Pruebas + compilación + paquete de distribución (`dagitim\*.zip`) |

La documentación para desarrolladores y los comentarios del código fuente están en turco.
Más: [docs/GELISTIRME.md](docs/GELISTIRME.md) · Estructura del código: [docs/MIMARI.md](docs/MIMARI.md) ·
Contribuir: [CONTRIBUTING.md](CONTRIBUTING.md) · Cambios: [CHANGELOG.md](CHANGELOG.md)

### Estructura del proyecto

```
app/        Aplicación principal (src: código, tests: pruebas, assets: fuentes e icono)
giris/      Asistente de inicio de sesión (programa aparte; solo se ejecuta al iniciar sesión)
araclar/    Scripts de compilación, empaquetado y medición
docs/       Documentación y resultados de pruebas
```

## Licencia

El código fuente tiene licencia [MIT](LICENSE). Los componentes incluidos (GStreamer, FFmpeg, fuentes y otros) se rigen
por sus propias licencias: [docs/UCUNCU-TARAF-LISANSLAR.md](docs/UCUNCU-TARAF-LISANSLAR.md).
