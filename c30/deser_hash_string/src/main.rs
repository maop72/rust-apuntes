use serde_json::Value;
use std::collections::HashMap;

fn procesar(datos: HashMap<String, Value>) {
    for (clave, valor) in &datos {
        println!("{}: {}", clave, valor.as_str().unwrap());
    }
}

fn main() {
    let cadena_json = r#"
    {
        "nombre": "eth0",
        "direccion_ip": "192.168.1.10",
        "mascara": "255.255.255.0",
        "protocolo": "IPv4"
    }
    "#;

    match serde_json::from_str::<HashMap<String, Value>>(cadena_json) {
        Ok(datos) => procesar(datos),
        Err(error) => println!("Error al deserializar: {}", error),
    }
}
