# ferrotask

ferrotask será un administrador de tareas de escritorio para Windows escrito en Rust.
Este esqueleto define tres crates y aún no incluye lógica de negocio ni interfaz.

- **ferrotask-core** contendrá el modelo de tareas y las reglas independientes del sistema operativo.
- **ferrotask-windows** integrará el núcleo con las API de Windows.
- **ferrotask-app** será el ejecutable que conectará ambos crates con la interfaz.

Para ejecutar el binario en desarrollo, usa `cargo run -p ferrotask-app`.
Para probar todo el workspace, usa `cargo test --workspace`.
