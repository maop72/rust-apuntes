use serde_json::Value;
use std::collections::HashMap;

fn procesar(datos: HashMap<String, Value>) {
    for (clave, valor) in &datos {
        println!("{}: {}", clave, valor);
    }
}

fn main() {
    let cadena_json = r#"
    {
        "nombre": "eth0",
        "mtu": 1500,
        "activa": true
    }
    "#;

    let datos = serde_json::from_str::<HashMap<String, Value>>(cadena_json)
        .expect("Error al deserializar");

    procesar(datos);
}
