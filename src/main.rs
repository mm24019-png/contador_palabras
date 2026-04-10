use std::fs;
use std::io;

fn main() {
    // Pedir palabra al usuario
    let mut palabra = String::new();
    println!("Ingrese la palabra a buscar:");
    io::stdin()
        .read_line(&mut palabra)
        .expect("Error al leer la palabra");

    let palabra = palabra.trim().to_lowercase();

    // Leer archivo
    let contenido = fs::read_to_string("libro.txt")
        .expect("No se pudo leer el archivo");

    let texto = contenido.to_lowercase();

    // Separar palabras
    let palabras: Vec<&str> = texto
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
        .collect();

    // Contar coincidencias
    let contador = palabras.iter()
        .filter(|&&p| p == palabra)
        .count();

    println!("La palabra '{}' aparece {} veces.", palabra, contador);
}
