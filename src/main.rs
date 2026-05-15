// FASE 1: Implementación de estructura base
// Se usa Box<Nodo> para manejar la recursividad en el Heap.
// Option permite manejar la ausencia de nodos de forma segura.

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

fn main() { println!("Radar iniciado: Fase 1 completa"); }
