# SST Gold — Nwash

Reinicio arquitectónico independiente de Blue y Green. Rust nativo, sin tecnologías web. Primera fase: intérprete Nwash y comandos internos; ninguna otra funcionalidad SST.

## Arquitectura

Monolito modular, con límites de dependencia comprobables por Cargo:

- `nwash-core`: contratos de comandos, salida estructurada, parser, estado de sesión y evaluación; sin Windows, SDL, procesos externos ni acceso directo al sistema de archivos.
- `nwash-native`: comandos internos y adaptadores de plataforma. Acceso mediante Rust std o APIs documentadas del sistema operativo. No recurre a ejecutables administrativos externos.
- `nwash-cli`: adaptador de entrada/salida local para validar la semántica del intérprete. No es el frontend gráfico definitivo.
- Futuro (no implementado): frontend Rust/SDL, formatter, módulos de administración Windows. El frontend consume los mismos resultados estructurados; nunca conoce las APIs Win32.

Dependencias: CLI → native/core; native → core; core no depende de los otros paquetes. Registro de comandos por módulo, sin un switch central por cada comando. Estado de sesión separado del proceso global. El núcleo no depende de la presentación.

## Seguridad y distribución

No se inicia CMD, PowerShell, Bash ni aplicaciones externas. No se busca ejecutables en PATH. No se altera Defender, ASR, ACL del sistema ni se solicitan privilegios. Nwash no pretende eludir restricciones corporativas: el binario y la compilación siguen sujetos a ellas. No hay instalador, actualizador, broker, persistencia ni servicio.

## Alcance de esta primera entrega

Núcleo interactivo, tokenización de comillas, expansión de variables, pipelines internos, estado de sesión, códigos de salida, registro y ayuda de comandos, navegación y listado de archivos, operaciones de texto. No se declara compatibilidad Bash 5.3 completa. No se migran automáticamente los comandos Windows de Blue: se deberán implementar contra APIs nativas, según alcance autorizado.

Guía de referencia de la versión anterior: https://github.com/glitchaka/sst-blueversion/blob/v0.1.15-blue.8/guide/bash-nwash.txt

## Compilación

`cargo build --release -p nwash-cli` desde un entorno de desarrollo autorizado. Binario `nwash.exe` en Windows. No se incluye un binario publicado ni se garantiza la aceptación por ASR.
