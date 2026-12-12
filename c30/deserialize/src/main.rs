use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Interfaz {
    nombre: String,
    mtu: u32,
    activa: bool,
}

fn main() {
    let cadena_json = r#"
        {
            "nombre": "eth0",
            "mtu": 1500,
            "activa": true
        }
    "#;

    let interfaz = serde_json::from_str::<Interfaz>(cadena_json)
        .expect("Error al deserializar");

    println!("{:?}", interfaz);
}
