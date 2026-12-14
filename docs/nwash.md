# Nwash 0.1 — base funcional

Comandos internos: help, echo, pwd, cd, ls, cat, grep, wc, head, tail, env, export, unset, true, false, :, exit.
Variables de sesión: NOMBRE=VALOR, $NOMBRE, ${NOMBRE}, $?, HOME, PWD, OLDPWD. No se heredan variables ambientales arbitrarias.
Pipelines internos: echo hola | grep hola | wc. No lanzan procesos ni usan tuberías del sistema; transportan Value.
Comillas simples/literales y dobles/con expansión. Rutas Windows conservan barras inversas ordinarias. grep es búsqueda literal, no expresiones regulares.
No implementados: ejecución externa, operadores de control, redirecciones, globbing, scripts Bash complejos, funciones, jobs, señales, comandos administrativos Windows, interfaz SDL. Un comando desconocido devuelve 127. Un operador no soportado devuelve 2.
Los accesos a archivos se realizan con Rust std, bajo los permisos actuales de Windows. No hay elevación, bypass ni cambios de política.
La salida de comandos es tipada (texto/tabla/vacío), separada de stderr y código de estado.
No se han ejecutado compilaciones ni pruebas. No hay release binaria.
