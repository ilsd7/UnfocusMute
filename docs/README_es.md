<img align="left" src="../assets/app-icon.svg" width="160" height="160" alt="">

<ul type="none">
  <li>
    <summary><h1>UnfocusMute</h1></summary>
    Silencia automáticamente los juegos y las aplicaciones seleccionados cuando cambias de ventana<br>
    y restablece el sonido cuando vuelves a ellos.
  </li>
</ul>

<br clear="left">

<div align="center">
  <p>
    <a href="../README.md"><img src="https://img.shields.io/badge/English-485665?style=flat" alt="English"></a>
    <a href="README_ko.md"><img src="https://img.shields.io/badge/%ED%95%9C%EA%B5%AD%EC%96%B4-485665?style=flat" alt="한국어"></a>
    <a href="README_ja.md"><img src="https://img.shields.io/badge/%E6%97%A5%E6%9C%AC%E8%AA%9E-485665?style=flat" alt="日本語"></a>
    <a href="README_zh-CN.md"><img src="https://img.shields.io/badge/%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87-485665?style=flat" alt="简体中文"></a>
    <a href="README_es.md"><img src="https://img.shields.io/badge/Espa%C3%B1ol-2563a1?style=flat" alt="Español"></a>
    <a href="README_fr.md"><img src="https://img.shields.io/badge/Fran%C3%A7ais-485665?style=flat" alt="Français"></a>
    <a href="README_pt.md"><img src="https://img.shields.io/badge/Portugu%C3%AAs-485665?style=flat" alt="Português"></a>
    <a href="README_hi.md"><img src="https://img.shields.io/badge/Hindi-485665?style=flat" alt="Hindi"></a>
    <a href="README_ar.md"><img src="https://img.shields.io/badge/Arabic-485665?style=flat" alt="Arabic"></a>
  </p>
  <p>
    <a href="https://github.com/ilsd7/UnfocusMute/releases/latest/download/UnfocusMute-windows-x64.zip" title="Descargar UnfocusMute-windows-x64.zip"><img src="https://img.shields.io/github/downloads/ilsd7/UnfocusMute/UnfocusMute-windows-x64.zip?style=flat&amp;color=238636&amp;label=Downloads&amp;displayAssetName=false" alt="Descargar el ZIP más reciente para Windows x64"></a>
    <a href="https://github.com/ilsd7/UnfocusMute/releases/latest"><img src="https://img.shields.io/github/v/release/ilsd7/UnfocusMute?style=flat&amp;label=Release&amp;color=0078D4" alt="Última versión"></a>
    <a href="../LICENSE"><img src="https://img.shields.io/badge/License-Apache--2.0-7851a9?style=flat" alt="Licencia Apache-2.0"></a>
  </p>

  <br>
  <p><sub>Fully local &nbsp;·&nbsp; Privacy-first &nbsp;·&nbsp; No installation required</sub></p>
  <p>
    <img src="images/screenshot_es.png" width="800" alt="Ventana principal de UnfocusMute">
  </p>
</div>

---

<br>

## ¿Qué es UnfocusMute?

UnfocusMute es una aplicación ligera para la bandeja del sistema de Windows. Silencia automáticamente los juegos y las aplicaciones que elijas cuando pasan a segundo plano y reactiva el sonido cuando vuelven al primer plano.

Resulta especialmente útil si un juego no permite silenciar el sonido en segundo plano y quieres dejarlo abierto mientras cambias de ventana con `Alt`+`Tab` para hacer otra cosa. También puedes usarlo con cualquier otra aplicación, incluido el navegador.

UnfocusMute es una aplicación nativa de Windows escrita en Rust. El ejecutable ocupa unos 500 KB. Puedes usarlo directamente, sin instalar la aplicación ni un entorno de ejecución adicional.

<br>

## Descarga

Compatible con Windows 10 (versión 1703 o posterior) y Windows 11.

<a href="https://github.com/ilsd7/UnfocusMute/releases/latest/download/UnfocusMute-windows-x64.zip" title="Descargar UnfocusMute-windows-x64.zip"><img src="images/download-windows-x64-es.svg" alt="Descargar para Windows (x64)"></a>

Descomprime el archivo ZIP que has descargado y mueve la carpeta `UnfocusMute-windows-x64` al lugar que prefieras.<br>
Luego ejecuta el archivo `.exe` que contiene (por ejemplo, `UnfocusMute-v2.0.0.exe`).

> **Nota:** Como la firma de código es costosa, el ejecutable de Windows se distribuye sin firmar. Por eso, la primera vez que lo ejecutes puede aparecer una advertencia de SmartScreen o de «editor desconocido». Para comprobar el origen y la integridad del archivo, consulta [Transparencia y verificación de archivos de la versión](#transparencia-y-verificación-de-archivos-de-la-versión).

<br>

## Uso

1. Abre UnfocusMute.
2. Abre el juego o la aplicación que quieras registrar y reproduce algún sonido para que aparezca en la lista `Audio detectado`.
3. Vuelve a UnfocusMute, selecciona la aplicación en la lista o escribe su nombre de archivo y haz clic en `Registrar`.

¡Listo!

> **¿La aplicación no aparece en la lista?** Cambia de `Audio detectado` a `Todas las apps` para ver todas las aplicaciones en ejecución.<br>
> Si no conoces el nombre del archivo, [consulta cómo encontrarlo](#buscar-el-nombre-de-archivo-de-la-aplicación).

### Buscar el nombre de archivo de la aplicación

1. Abre el juego o la aplicación que quieras registrar y luego abre el Administrador de tareas de Windows.
2. En `Procesos`, ordena la lista por uso de `CPU` de mayor a menor, haz clic con el botón derecho en la aplicación y selecciona `Propiedades`.
3. En la ventana de propiedades, comprueba el nombre del archivo con su extensión, por ejemplo, `game.exe`.

### Consejos

- Si el resto del nombre del archivo aparece en gris en el cuadro de búsqueda, pulsa `Tab` o `Intro` para completarlo automáticamente.
- En la lista de aplicaciones registradas, haz clic con el botón derecho en la selección para pausar o reanudar la supervisión solo de esas aplicaciones.
- Puedes usar UnfocusMute sin ratón con `Tab`, las teclas de dirección (`←` `↑` `↓` `→`) e `Intro`.
- Arrastra las aplicaciones registradas para cambiar el orden de la lista. Con `Ctrl+↑` o `Ctrl+↓` puedes mover la aplicación seleccionada una posición hacia arriba o hacia abajo.
- Mantén pulsada la tecla `Ctrl` y haz clic en las aplicaciones para seleccionarlas una a una. Para seleccionar varias consecutivas, haz clic en la primera y, con `Mayús` pulsada, en la última.
- En la lista de aplicaciones registradas, haz doble clic en la que te interese para añadir una nota. También puedes hacer clic con el botón derecho y elegir `Editar nota`.
- Si silencias una aplicación manualmente, UnfocusMute la deja en silencio. Si la aplicación tiene varias sesiones de audio, puedes aprovechar esta función para escuchar solo la que te interese. Pausa la supervisión, silencia las demás sesiones en el `Mezclador de volumen` de Windows y reanuda la supervisión.

<br>

## Solución de problemas

**No se oye la aplicación:** Si UnfocusMute se cierra de forma inesperada, la aplicación puede quedar silenciada. Abre el `Mezclador de volumen` de Windows y reactiva el sonido de esa aplicación.

**Si aparece un mensaje de error en la parte superior de la ventana principal**, haz clic en él para ver la explicación y los datos de diagnóstico.

Si el problema continúa, [abre una incidencia en GitHub](https://github.com/ilsd7/UnfocusMute/issues/new/choose).

Si sospechas que hay una vulnerabilidad de seguridad, no publiques los detalles en una incidencia pública. Sigue las instrucciones de [SECURITY.md](../SECURITY.md) para notificarla en privado.

<br>

## Conviene saber

**Compatibilidad con sistemas antitrampas:** UnfocusMute consulta en Windows qué ventana está en primer plano y usa Core Audio para silenciar o reactivar el sonido. Como funciona fuera del proceso del juego, esperamos que sea compatible con la mayoría de los sistemas antitrampas, aunque no podemos garantizarlo en todos los juegos.

**Registro por PID:** Al registrar una aplicación, se incluyen por defecto todos los procesos con el mismo nombre de archivo. Para silenciar solo uno de ellos, marca `PID` y selecciónalo en la lista. Si el PID cambia al reiniciar la aplicación, tendrás que registrar el nuevo PID.

En Windows, la sesión de audio y la ventana en primer plano pueden tener PID distintos, por lo que el PID por sí solo no siempre permite saber de qué ventana procede el sonido. Si cambias a la ventana de otro proceso con el mismo nombre de archivo, UnfocusMute interpreta que has vuelto a la aplicación registrada y reactiva el sonido. No puedes mantener una instancia silenciada mientras usas otra ventana de ese ejecutable. Cuando trabajas en otra aplicación, sí puedes silenciar solo el PID registrado y seguir oyendo las demás instancias.

<br>

## Archivo de configuración

Si necesitas revisar directamente el archivo de configuración o hacer una copia de seguridad, haz clic en `Abrir carpeta de configuración` en Configuración. Se abrirá el Explorador de archivos en la carpeta `%APPDATA%\UnfocusMute`, donde se guarda la configuración.

También puedes editar `config.json` directamente. Cuando UnfocusMute recupera automáticamente un archivo de configuración dañado, guarda una copia del original como `config.invalid-<timestamp>.json` y crea un archivo nuevo con la configuración actual o los valores predeterminados.

<br>

## Seguridad y privacidad

UnfocusMute se ejecuta de forma completamente local. Funciona con normalidad aunque no tengas conexión a internet y no requiere permisos de administrador. Tampoco realiza solicitudes de red automáticas, ni usa telemetría, ni envía informes de fallos ni registros a servicios remotos, ni recopila datos.

La detección de sesiones de audio y el control de silencio solo usan las API Core Audio de Windows. UnfocusMute no inyecta código en las aplicaciones de destino, no lee su memoria ni intercepta la entrada que reciben.

<details>
<summary><strong>Información que guarda</strong></summary>

UnfocusMute solo guarda en `%APPDATA%\UnfocusMute\config.json` la configuración necesaria para funcionar.

- Nombres de los procesos registrados y orden en que aparecen en la lista
- PID registrados directamente
- Qué aplicaciones registradas ha silenciado UnfocusMute
- Notas que escribas
- Idioma y configuración elegidos
- Posición y tamaño de la ventana

Si activas el inicio automático al iniciar sesión en Windows, la ruta del ejecutable actual también se guarda en el valor `UnfocusMute` de `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run`.

UnfocusMute solo guarda la información indicada arriba y no la envía fuera de tu dispositivo.

</details>

<details>
<summary><strong>Eliminar UnfocusMute por completo</strong></summary>

1. Si activaste `Ejecutar al iniciar sesión en Windows`, desactívalo primero desde `Configuración`.
2. Haz clic con el botón derecho en el icono de la bandeja y selecciona `Salir`.
3. Elimina la carpeta `UnfocusMute-windows-x64` y la carpeta `%APPDATA%\UnfocusMute`.

Si ya eliminaste el ejecutable y no puedes desactivar el inicio automático, elimina el valor `UnfocusMute` de `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run`.

</details>

<br>

## Transparencia y verificación de archivos de la versión

UnfocusMute está diseñado para usarse de forma segura en entornos habituales, por lo que la mayoría de los usuarios no necesitan realizar los pasos de verificación que se indican a continuación.

Sin embargo, si prefieres no confiar únicamente en el desarrollador o das especial importancia a la seguridad de la cadena de suministro de software, puedes usar este procedimiento público para verificar el origen y la integridad de los archivos descargados.

### Por qué se necesita una verificación independiente

Aunque revises el código fuente del repositorio y determines que es seguro, no puedes dar por hecho que los archivos de una versión publicada en GitHub se crearon realmente a partir de ese código. Si se compromete la cuenta del desarrollador o se abusa de los permisos de publicación, podrían distribuirse archivos ajenos al código fuente publicado.

La comparación de hashes SHA-256 permite confirmar que un archivo descargado coincide con la suma de comprobación publicada, pero no demuestra qué código fuente y entorno de compilación lo generaron.

Para abordar de forma transparente estos riesgos de la cadena de suministro, UnfocusMute publica un método que permite verificar directamente que un archivo de una versión publicada en GitHub es un artefacto oficial generado por GitHub Actions a partir del commit al que apunta la etiqueta de esa versión.

<details>
<summary><strong>Mostrar los pasos de verificación</strong></summary>

### Verificar el origen de la compilación

Usa `UnfocusMute-windows-x64.zip` tal como lo descargaste de la página de la versión. [Instala GitHub CLI](https://cli.github.com/) y abre PowerShell en la carpeta donde guardaste el archivo. Si se te pide que inicies sesión, ejecuta `gh auth login`.

Sustituye `vX.Y.Z` por la etiqueta que aparece en la página de la versión y ejecuta los comandos siguientes. GitHub CLI obtiene de GitHub el registro de compilación firmado del paquete (declaración de procedencia SLSA).

```powershell
$version = "vX.Y.Z"
$sourceRef = "refs/tags/$version"
$workflow = "ilsd7/UnfocusMute/.github/workflows/release.yml"

gh attestation verify .\UnfocusMute-windows-x64.zip `
  -R ilsd7/UnfocusMute `
  --source-ref $sourceRef `
  --signer-workflow $workflow `
  --deny-self-hosted-runners
```

GitHub CLI compara el hash SHA-256 del archivo con el valor registrado y comprueba que el flujo de publicación de la etiqueta elegida firmó la declaración en un ejecutor alojado por GitHub. Si la verificación es correcta, el archivo que has descargado es el paquete oficial que GitHub Actions generó a partir del código fuente público de esa versión. Si confías en ese código y en el proceso de compilación, puedes usar el paquete con tranquilidad.

### Comparar la suma de comprobación (opcional)

Descarga también `UnfocusMute-windows-x64.zip.sha256` de la misma página y guárdalo junto al archivo ZIP. Los comandos siguientes comparan el hash SHA-256 del archivo comprimido con el valor que figura en el archivo de verificación.

```powershell
$expectedHash = ((Get-Content .\UnfocusMute-windows-x64.zip.sha256 -TotalCount 1) -split '\s+')[0]
$actualHash = (Get-FileHash .\UnfocusMute-windows-x64.zip -Algorithm SHA256).Hash

if ($actualHash -ne $expectedHash) {
  throw "La verificación SHA-256 ha fallado."
}

"SHA-256 verificado: $actualHash"
```

</details>

<br>

## Compilar desde el código fuente

El objetivo recomendado para las versiones publicadas es `x86_64-pc-windows-msvc`. Ejecuta los siguientes comandos en PowerShell 7 desde la raíz del repositorio.

Herramientas necesarias:

- Rust (la versión indicada en [`rust-toolchain.toml`](../rust-toolchain.toml))
- Herramientas de compilación de Microsoft C++ (MSVC para x64/x86)
- SDK de Windows 10 (versión 1703 o posterior) o de Windows 11

<details>
<summary>Mostrar comandos de compilación y empaquetado</summary>

Si usas rustup y te falta el objetivo x64 MSVC, añádelo con `rustup target add x86_64-pc-windows-msvc`.

**Compilar solo el ejecutable**

```powershell
cargo build --release --target x86_64-pc-windows-msvc --locked
```

Ejecutable:

```text
target\x86_64-pc-windows-msvc\release\unfocusmute.exe
```

**Crear el ZIP de distribución**

El siguiente script compila el ejecutable y crea el ZIP en un solo paso. Para reducir el tamaño del ejecutable x64, ejecuta primero `rustup component add rust-src`. Así, el script también optimizará la biblioteca estándar de Rust con opciones de compilación experimentales.

```powershell
pwsh -NoProfile -ExecutionPolicy Bypass -File scripts\package-windows.ps1
```

El script genera `dist\UnfocusMute-windows-x64.zip` y el archivo de verificación SHA-256 `dist\UnfocusMute-windows-x64.zip.sha256`. El ZIP contiene `UnfocusMute-v<version>.exe`, `LICENSE` y `THIRD_PARTY_NOTICES.md`.

**Actualizar los avisos de licencias de terceros**

Solo necesitas `cargo-about` para actualizar `THIRD_PARTY_NOTICES.md`.

```powershell
cargo about generate about.hbs -c about.toml --locked --offline -o THIRD_PARTY_NOTICES.md
```

</details>

<br>

## Licencia

Apache License 2.0. Consulta [LICENSE](../LICENSE) para más detalles.

Consulta [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md) para los avisos de licencias de crates de Rust de terceros.
