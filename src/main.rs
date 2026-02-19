// Universidad del Valle de Guatemala
// Investigación Lenguaje de programación - Entrega #2
// Programa Ejemplo: Rust


use std::collections::HashMap;

fn main() {
    let mut estudiantes = HashMap::new();

    // Insertar datos
    estudiantes.insert("Ana", 85);
    estudiantes.insert("Luis", 92);
    estudiantes.insert("Carlos", 78);

    // Mostrar todos los datos
    for (nombre, nota) in &estudiantes {
        println!("{} tiene una nota de {}", nombre, nota);
    }

    // Buscar una nota específica
    match estudiantes.get("Luis") {
        Some(nota) => println!("La nota de Luis es {}", nota),
        None => println!("Estudiante no encontrado"),
    }
}