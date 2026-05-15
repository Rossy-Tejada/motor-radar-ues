// FASE 1 y 2
#[derive(Debug, Clone)]
struct Vuelo { id: String, altitud: u32 }

struct Nodo {
    vuelo: Vuelo,
    izquierdo: Option<Box<Nodo>>,
    derecho: Option<Box<Nodo>>,
    altura: i32,
}

impl Nodo {
    fn nuevo(vuelo: Vuelo) -> Self {
        Nodo { vuelo, izquierdo: None, derecho: None, altura: 1 }
    }
}

// FASE 2: Localización de Vuelos
fn buscar_vuelo(nodo: &Option<Box<Nodo>>, altitud: u32) -> Option<&Vuelo> {
    match nodo {
        Some(n) => {
            if altitud == n.vuelo.altitud { Some(&n.vuelo) }
            else if altitud < n.vuelo.altitud { buscar_vuelo(&n.izquierdo, altitud) }
            else { buscar_vuelo(&n.derecho, altitud) }
        }
        None => None,
    }
}

fn main() { println!("Radar: Fase 2 (Búsqueda) integrada"); }
