# ferrotask

ferrotask es un administrador de tareas de escritorio para Windows escrito en Rust.

## Ejecución

Desde la raíz del workspace, ejecuta `cargo run -p ferrotask-app`. Para probar
los tres crates sin abrir ventanas, usa `cargo test --workspace`.
El registro usa el nivel `info` por defecto y se ajusta con `RUST_LOG`.
El renderizador wgpu usa DirectX 12 salvo que definas `WGPU_BACKEND`.

## Interfaz

`ferrotask-app` usa iced. Un hilo consulta a `ferrotask-windows` cada segundo
y se pausa al minimizar la ventana. La aplicación recibe las muestras por un
canal, agrupa los procesos con `ferrotask-core` y conserva la última lectura
válida si hay un error. El estado de la interfaz gestiona el orden, las filas
expandidas y los cambios de tema y acento de Windows. Las vistas solo presentan
ese estado y envían mensajes al interactuar con la tabla y las pestañas.
