<div align="center">
  <img src="images/app-icon.png" width="128" height="128" alt="">
  <h1>UnfocusMute</h1>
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
    <br><br>
    <a href="https://github.com/ilsd7/UnfocusMute/releases/latest/download/UnfocusMute-windows-x64.zip" title="Descargar UnfocusMute-windows-x64.zip"><img src="https://img.shields.io/github/downloads/ilsd7/UnfocusMute/UnfocusMute-windows-x64.zip?style=flat&amp;color=238636&amp;label=Downloads&amp;displayAssetName=false" alt="Descargar el ZIP más reciente para Windows x64"></a>
    <a href="https://github.com/ilsd7/UnfocusMute/releases/latest"><img src="https://img.shields.io/github/v/release/ilsd7/UnfocusMute?style=flat&amp;label=Release&amp;color=0078D4" alt="Última versión"></a>
    <a href="../LICENSE"><img src="https://img.shields.io/badge/License-Apache--2.0-7851a9?style=flat" alt="Licencia Apache-2.0"></a>
  </p>

  <br>
  <p>Silencia automáticamente los juegos y las aplicaciones seleccionados cuando cambias de ventana y restablece el sonido cuando vuelves a ellos.</p>

  <br>
  <p><sub>Fully local &nbsp;·&nbsp; Privacy-first &nbsp;·&nbsp; No installation required</sub></p>
  <p>
    <img src="images/screenshot_es.png" width="700" alt="Ventana principal de UnfocusMute">
  </p>
</div>

---

<br>

### ¿Qué es UnfocusMute?

UnfocusMute es una aplicación ligera para la bandeja del sistema de Windows. Silencia automáticamente los juegos y las aplicaciones que elijas cuando pasan a segundo plano y reactiva el sonido cuando vuelven al primer plano.

Resulta especialmente útil cuando cambias de ventana con `Alt`+`Tab` y el juego no ofrece la opción de silenciar el audio en segundo plano. También funciona con otras aplicaciones, como el navegador.

Esta aplicación nativa de Windows está escrita en Rust. El ejecutable ocupa unos 500 KB y no requiere instalación ni un entorno de ejecución adicional.

<br>

## Descarga

Compatible con Windows 10 (versión 1703 o posterior) y Windows 11.

<a href="https://github.com/ilsd7/UnfocusMute/releases/latest/download/UnfocusMute-windows-x64.zip" title="Descargar UnfocusMute-windows-x64.zip"><img src="images/download-windows-x64-es.svg" alt="Descargar para Windows (x64)"></a>

Descomprime el archivo ZIP que has descargado y mueve la carpeta `UnfocusMute-windows-x64` al lugar que prefieras.<br>
Luego ejecuta el archivo `.exe` que contiene (por ejemplo, `UnfocusMute-v2.0.1.exe`).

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

- Si el cuadro de búsqueda te sugiere un nombre de archivo, presiona `Tab` o `Enter` (`Intro`) para completarlo automáticamente.
- En la lista de aplicaciones registradas, abre el menú con un clic derecho para pausar o reanudar la supervisión solo de las aplicaciones seleccionadas.
- Para moverte por UnfocusMute solo con el teclado, usa `Tab`, las teclas de dirección (`←` `↑` `↓` `→`), `Enter` y `Esc`.
- Arrastra las aplicaciones registradas para cambiar el orden de la lista. Con `Ctrl+↑` o `Ctrl+↓` puedes mover la aplicación seleccionada una posición hacia arriba o hacia abajo.
- Mantén presionada la tecla `Ctrl` y haz clic en las aplicaciones para seleccionarlas una a una. Para seleccionar varias consecutivas, haz clic en la primera y luego en la última con `Shift` (`Mayús`) presionada.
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

**Compatibilidad con sistemas antitrampas:** UnfocusMute consulta en Windows qué ventana está en primer plano y usa Core Audio para silenciar o reactivar el sonido. Como funciona fuera del proceso del juego, debería ser compatible con la mayoría de los sistemas antitrampas, aunque no se puede garantizar la compatibilidad con todos los juegos.

<details>
<summary><strong>Registro por PID</strong></summary>

Al registrar una aplicación, se incluyen por defecto todos los procesos con el mismo nombre de archivo. Para silenciar solo uno de ellos, marca `PID` y selecciónalo en la lista. Si el PID cambia al reiniciar la aplicación, tendrás que registrar el nuevo PID.

En Windows, la sesión de audio y la ventana en primer plano pueden tener PID distintos, por lo que el PID por sí solo no siempre permite saber de qué ventana procede el sonido. Si cambias a la ventana de otro proceso con el mismo nombre de archivo, UnfocusMute interpreta que has vuelto a la aplicación registrada y reactiva el sonido.

Por eso, no puedes mantener silenciado un solo proceso mientras usas otra ventana abierta con el mismo ejecutable. Si trabajas en otra aplicación, sí puedes silenciar solo el proceso que registraste por PID y seguir oyendo los demás.

</details>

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

- Nombres de archivo de los procesos registrados y orden en que aparecen en la lista
- PID registrados directamente
- Si la supervisión está activada para cada aplicación registrada
- Qué aplicaciones registradas ha silenciado UnfocusMute
- Notas que escribas
- Idioma, tema, opciones de inicio y demás ajustes de la aplicación
- Posición y tamaño de la ventana

Si activas `Ejecutar al iniciar sesión en Windows`, la ruta del ejecutable se guarda en el valor `UnfocusMute` de `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run`. Si también activas `Iniciar en la bandeja del sistema`, se añade `--minimized` al comando de inicio.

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

Valoro la transparencia y la privacidad. Por eso comparto estas instrucciones para que cualquiera pueda verificar por su cuenta el origen y la integridad de los archivos que publico.

La verificación es opcional, pero entender por qué es útil también te ayudará cuando descargues otros programas de código abierto.

### ¿Por qué verificar los archivos de una versión?

Aunque el código fuente público sea seguro, no puedes dar por hecho que los archivos de una versión publicada en GitHub también lo sean. Un atacante podría tomar el control de la cuenta de un desarrollador y subir archivos maliciosos. También es posible que un desarrollador introduzca deliberadamente código malicioso solo en los archivos que distribuye.

Comparar los hashes SHA-256 permite comprobar si el archivo descargado coincide con el publicado. La marca [Immutable](https://docs.github.com/en/code-security/concepts/supply-chain-security/immutable-releases) también indica que nadie lo ha sustituido desde su publicación. Sin embargo, esos datos no bastan para saber si el archivo original se generó a partir del código fuente público.

Para que puedas rastrear el origen de los archivos, UnfocusMute ofrece una **declaración de procedencia de la compilación**. Este registro firmado incluye el hash del archivo e indica qué flujo de trabajo de GitHub Actions se ejecutó y a qué commit corresponde esa ejecución.

Aunque `github-actions` figure como autor de la versión y la declaración sea válida, conviene revisar el flujo de trabajo para saber qué código compila realmente y qué archivos publica. Esto se debe a que un flujo puede descargar un archivo compilado en otro entorno, generar una declaración de procedencia firmada para ese archivo y publicarlo sin cambios.

En UnfocusMute, el [flujo de compilación](../.github/workflows/ci.yml) ejecuta en Windows el [script de compilación y empaquetado](../scripts/package-windows.ps1) para crear el ZIP a partir del código fuente público. A continuación, el [flujo de publicación](../.github/workflows/release.yml) genera y firma la declaración de procedencia de ese ZIP.

<details>
<summary><strong>Verificar el origen de la compilación con GitHub CLI</strong></summary>

El siguiente script de PowerShell consulta en GitHub a qué commit apunta actualmente la etiqueta de la versión y luego verifica la declaración de procedencia SLSA del ZIP.

[Instala GitHub CLI](https://cli.github.com/) y abre PowerShell en la carpeta donde guardaste el archivo. Si se te pide que inicies sesión, ejecuta `gh auth login`.

Ejecuta el script completo. Cuando se te pida, introduce la etiqueta que aparece en la página de la versión.

```powershell
try {
    & {
        $ErrorActionPreference = "Stop"

        $files = @(Get-ChildItem -Path '*UnfocusMute*.zip' -File -Force | Sort-Object Name)
        if ($files.Count -eq 0) {
            throw "En esta carpeta no hay ningún ZIP cuyo nombre contenga UnfocusMute."
        }

        $number = 1
        if ($files.Count -gt 1) {
            for ($i = 0; $i -lt $files.Count; $i++) {
                Write-Host "$($i + 1). $($files[$i].Name)"
            }
            $choice = Read-Host "Introduce el número del ZIP que quieres verificar"
            if (-not [int]::TryParse($choice, [ref]$number) -or
                $number -lt 1 -or $number -gt $files.Count) {
                throw "Elige un número de la lista."
            }
        }
        $zip = $files[$number - 1]

        $version = (Read-Host "Introduce la etiqueta de la versión (por ejemplo, v2.0.1)").Trim()
        Write-Host
        if (-not $version) { throw "Debes introducir la etiqueta de la versión." }

        # El prefijo v es opcional.
        if ($version -match '^[0-9]') { $version = "v$version" }

        $repo = "ilsd7/UnfocusMute"
        $tagRef = "refs/tags/$version"
        $workflow = "$repo/.github/workflows/release.yml"

        $commitSha = gh api "repos/$repo/commits/$tagRef" --jq '.sha'  # Solo el SHA del commit
        if ($LASTEXITCODE -ne 0 -or
            $commitSha -isnot [string] -or
            $commitSha -notmatch '^[0-9a-f]{40}$') {
            throw "No se pudo obtener el SHA del commit asociado a la etiqueta."
        }

        $verifyArgs = @(
            '-R', $repo                           # Limita la verificación a este repositorio
            '--source-ref', $tagRef               # Comprueba la etiqueta de la versión
            '--source-digest', $commitSha         # Compara el SHA con el obtenido de GitHub
            '--signer-workflow', $workflow        # Exige la firma de este flujo de trabajo
            '--deny-self-hosted-runners'          # Rechaza declaraciones de ejecutores autohospedados
        )

        # gh también usa stderr para mostrar el progreso. Por eso se comprueba el código de salida.
        $details = & {
            $ErrorActionPreference = "Continue"
            gh attestation verify $zip.FullName @verifyArgs 2>&1
        }
        if ($LASTEXITCODE -ne 0) {
            throw "No se pudo verificar la procedencia de la compilación. $details"
        }

        "Procedencia de la compilación verificada: $($zip.Name) ($version)"
        "SHA del commit verificado: $commitSha"
        "https://github.com/$repo/commit/$commitSha"
    }
} catch { Write-Error -Message $_.Exception.Message }
```

Si la verificación se completa con éxito, el script muestra el SHA del commit y un enlace a los cambios en GitHub. En la página del commit, selecciona `Browse files` para revisar el código fuente completo, los dos flujos de trabajo y el script de compilación tal como estaban en ese momento.

Si confías en ese código y en el proceso de compilación, puedes usar el paquete con tranquilidad.

</details>

<details>
<summary><strong>Comparar la suma de comprobación sin GitHub CLI</strong></summary>

Al verificar la procedencia de la compilación también se comprueba el hash del ZIP. Si la verificación fue satisfactoria, puedes omitir esta comparación.

Para comprobar solo la integridad del archivo sin usar GitHub CLI, descarga el ZIP y `UnfocusMute-windows-x64.zip.sha256` de la misma versión. Guarda ambos archivos en una carpeta, abre PowerShell en ella y ejecuta el siguiente script completo.

```powershell
try {
    & {
        $ErrorActionPreference = "Stop"

        function Select-ReleaseFile($extension) {
            $files = @(Get-ChildItem -Path "*UnfocusMute*.$extension" -File -Force | Sort-Object Name)
            if ($files.Count -eq 0) {
                throw "En esta carpeta no hay ningún archivo .$extension cuyo nombre contenga UnfocusMute."
            }
            if ($files.Count -eq 1) { return $files[0] }

            for ($i = 0; $i -lt $files.Count; $i++) {
                Write-Host "$($i + 1). $($files[$i].Name)"
            }
            $choice = Read-Host "Introduce el número del archivo .$extension que quieras usar"
            $number = 0
            if (-not [int]::TryParse($choice, [ref]$number) -or
                $number -lt 1 -or $number -gt $files.Count) {
                throw "Elige un número de la lista."
            }
            return $files[$number - 1]
        }

        $zip = Select-ReleaseFile "zip"
        $checksumFile = Select-ReleaseFile "sha256"

        $checksum = Get-Content -LiteralPath $checksumFile.FullName -Raw
        $actualHash = (Get-FileHash -LiteralPath $zip.FullName -Algorithm SHA256).Hash

        # Dos espacios separan el hash del nombre original del ZIP.
        $expected = "$actualHash  UnfocusMute-windows-x64.zip"
        if (-not $actualHash -or -not $checksum -or
            -not $checksum.TrimEnd().Equals($expected, [StringComparison]::OrdinalIgnoreCase)) {
            throw "La verificación SHA-256 ha fallado."
        }

        "SHA-256 verificado: $($zip.Name)"
        $actualHash
    }
} catch { Write-Error -Message $_.Exception.Message }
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
