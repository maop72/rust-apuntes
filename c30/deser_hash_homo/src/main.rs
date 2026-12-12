use std::collections::HashMap;

fn procesar(datos: HashMap<String, String>) {
    for (clave, valor) in &datos {
        println!("{}: {}", clave, valor);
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

    let datos = serde_json::from_str::<HashMap<String, String>>(cadena_json)
        .expect("Error al deserializar");

    procesar(datos);
}
