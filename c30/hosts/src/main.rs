use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Laboratorio {
    nombre: String,
    hosts: Vec<Host>,
}

#[derive(Debug, Deserialize)]
struct Host {
    ip: String,
    fqdn: String,
    host: String,
}

fn main() {
    let cadena_json = r#"
[
  {
    "nombre": "l2009",
    "hosts": [
      {
        "ip": "10.111.70.64", "fqdn": "f-l2009-pc00.aulas.eif.urjc.es", "host": "f-l2009-pc00"
      },
      {
        "ip": "10.111.70.65", "fqdn": "f-l2009-pc01.aulas.eif.urjc.es", "host": "f-l2009-pc01"
      }
    ]
  },
  {     
    "nombre": "l3103",
    "hosts": [
      { 
        "ip": "10.111.80.33", "fqdn": "f-l3103-pc00.aulas.eif.urjc.es", "host": "f-l3103-pc00"
      },
      { 
        "ip": "10.111.80.34",
        "fqdn": "f-l3103-pc01.aulas.eif.urjc.es",
        "host": "f-l3103-pc01"
      }
    ]
  }
]
    "#;

    match serde_json::from_str::<Vec<Laboratorio>>(&cadena_json) {
        Ok(laboratorios) => {
            for laboratorio in &laboratorios {
                println!("nombre:{}", laboratorio.nombre);
                for host in &laboratorio.hosts {
                    println!("\tip: {}", host.ip);
                    println!("\tfqdn: {}", host.fqdn);
                    println!("\thost: {}\n", host.host);
                }
            }
        }
        Err(error) => println!("Error al deserializar: {}", error),
    }
}
