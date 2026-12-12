fn procesar_vector(vector: Vec<String>) {
    for elemento in &vector {
        println!("{}", elemento);
    }
}

fn main() {
    let cadena_json = r#"
    [
        "192.168.1.1",
        "192.168.1.4",
        "192.168.1.5"
    ]
    "#;

    match serde_json::from_str::<Vec<String>>(cadena_json) {
        Ok(vector) => procesar_vector(vector),
        Err(error) => println!("Error al deserializar: {}", error),
    }
}
