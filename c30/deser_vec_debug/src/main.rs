fn main() {
    let cadena_json = r#"
    [
        "192.168.1.1",
        "192.168.1.4",
        "192.168.1.5"
    ]
    "#;

    let vector = serde_json::from_str::<Vec<String>>(cadena_json)
        .expect("Error al deserializar");

    println!("{:?}", vector);
}
