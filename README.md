# ITD Compiler 0.1

Compilador ITD en Rust con aplicación de escritorio Tauri 2, Svelte 5 y TypeScript. No requiere Java.

## Primera ejecución

### macOS

1. Instala las herramientas de línea de comandos de Xcode:

   ```sh
   xcode-select --install
   ```

2. Instala [Nix](https://nixos.org/download/). El archivo [`shell.nix`](shell.nix) declara Rust, Node.js, pnpm y GNU Make, así que no necesitas instalarlos por separado.
3. Desde la raíz del repositorio, abre el entorno, instala las dependencias y abre la aplicación:

   ```sh
   nix-shell
   make install
   make dev
   ```

Mantén abierta la terminal de `nix-shell` mientras trabajas. Para ejecutar una sola tarea sin entrar al shell interactivo, usa `nix-shell --run 'make check'`. La primera compilación de Rust tarda varios minutos; las siguientes son incrementales.

### Windows

Nix no funciona de forma nativa en Windows, así que las herramientas se instalan a mano:

1. Instala [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) con la carga de trabajo **Desarrollo para el escritorio con C++**.
2. Comprueba que tienes [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/). Windows 10 y 11 ya lo incluyen.
3. Instala Rust con [rustup](https://rustup.rs/) y la toolchain MSVC predeterminada. El archivo `rust-toolchain.toml` selecciona la versión estable.
4. Instala [Node.js](https://nodejs.org/) 22 o 24 y activa pnpm desde PowerShell:

   ```powershell
   corepack enable
   ```

5. Desde la raíz del repositorio, instala las dependencias y abre la aplicación:

   ```powershell
   pnpm install --frozen-lockfile
   pnpm tauri dev
   ```

Windows no trae `make`. Usa los comandos de `pnpm` y `cargo` equivalentes a cada objetivo del [`Makefile`](Makefile), o instala GNU Make (por ejemplo, `winget install GnuWin32.Make`) para usar la tabla siguiente. Las pruebas `make test-arm64` solo funcionan en Apple Silicon.

Más detalles en las [dependencias del sistema de Tauri 2](https://v2.tauri.app/start/prerequisites/).

## Comandos disponibles

Ejecuta todas las tareas mediante `make` desde la raíz del repositorio.

| Comando                 | Acción                                                                      |
| ----------------------- | --------------------------------------------------------------------------- |
| `make` / `make help`    | Mostrar los comandos disponibles.                                           |
| `make install`          | Instalar las dependencias del frontend respetando el lockfile.              |
| `make dev` / `make run` | Abrir la aplicación Tauri en desarrollo.                                    |
| `make web`              | Servir el frontend en el navegador.                                         |
| `make build`            | Compilar y empaquetar la aplicación Tauri.                                  |
| `make macos`            | Generar el instalador DMG para macOS.                                       |
| `make windows`          | Generar el instalador NSIS (`.exe`) para Windows x64; ejecútalo en Windows. |
| `make compile`          | Comprobar tipos y compilar el frontend.                                     |
| `make test`             | Ejecutar todas las pruebas del compilador y del frontend.                   |
| `make test-core`        | Probar el compilador y comparar la VM con el intérprete de referencia.      |
| `make test-arm64`       | Ejecutar las pruebas nativas ARM64 ignoradas (solo Apple Silicon).          |
| `make test-ui`          | Ejecutar las pruebas unitarias del frontend.                                |
| `make benchmark`        | Comparar el rendimiento de la VM y el intérprete de referencia.             |
| `make lint`             | Ejecutar el análisis estático y la comprobación de tipos.                   |
| `make format`           | Aplicar el formato del proyecto.                                            |
| `make format-check`     | Comprobar el formato sin modificar archivos.                                |
| `make check`            | Ejecutar formato, análisis estático, pruebas y compilación del frontend.    |

Antes de publicar cambios, ejecuta:

```sh
make check
```

## Instalador de Windows

Para generar el ejecutable desde cualquier sistema, abre **Actions**, ejecuta el flujo **Windows installer** y descarga el artefacto `itd-compiler-windows-x64`. El flujo usa un runner Windows y ejecuta `make windows`; el resultado es el instalador NSIS `.exe`.

En macOS, ejecuta `make macos`. El instalador quedará en `target/release/bundle/dmg/`.

Los ejemplos de sintaxis están en [`docs/language/examples`](docs/language/examples). Los límites y el modelo de seguridad están en [`docs/security.md`](docs/security.md).

## Ejemplos e inspección

El catálogo de la app carga doce programas con salida esperada: algoritmos, cuentas, inventario, composición y traits. Los archivos viven en `docs/language/examples`; la carpeta `invoice` demuestra ejecución entre módulos.

**Analizar** muestra AST y bytecode; **Ejecutar** usa la VM de pila. El apartado **AST** ofrece dos pestañas: **Sintáctico** (estructura del programa) y **Semántico** (estructura con tipos, símbolos resueltos y nodos de conversión implícita). Ambos árboles permiten ampliar la vista y seleccionar nodos para navegar al código.

Para comparar los árboles, analiza `let count := 2; let total := count + 0.5dec;`: el semántico muestra la conversión `Int → Decimal` y la resolución de `count`. Esta vista combina la estructura sintáctica con el análisis semántico, sin crear un tercer árbol. Los errores semánticos permiten una vista parcial; los errores léxicos o sintácticos dejan la vista semántica no disponible. Editar o cargar otra fuente limpia ambos resultados.

**Pila semántica** permite recorrer los atributos y reducciones reales del análisis: muestra la pila, los operandos consumidos, conversiones y ubicaciones. Es una inspección de tipos sobre el AST, distinta de la pila de ámbitos y de la VM. La captura está limitada a 4096 eventos sin detener el análisis. Consulte la [guía y demostración de la pila semántica](docs/language/semantic-stack.md).

Detalles: [bytecode y API](docs/language/bytecode.md), [cuádruplos](CUADRUPLOS.md), [backend Darwin ARM64](docs/language/arm64.md), [benchmark](docs/language/performance.md) y [verificación de la interfaz](apps/desktop/tests/README.md).
