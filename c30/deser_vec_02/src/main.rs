use serde_json::Value;

fn procesar_vector(vector: Vec<Value>) {
    for elemento in &vector {
        println!("{}", elemento.as_str().unwrap());
    }
}

fn main() {
    let json = r#"
    [
        "192.168.1.1",
        "192.168.1.4",
        "192.168.1.5"
    ]
    "#;

    match serde_json::from_str::<Vec<Value>>(json) {
        Ok(vector) => procesar_vector(vector),
        Err(error) => println!("Error al deserializar: {}", error),
    }
}
