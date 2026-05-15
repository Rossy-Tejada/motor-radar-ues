// ESTRUCTURAS DE DATOS - PARCIAL 3
// Sistema de Control de Radar con Árbol AVL

#[derive(Debug, Clone)]
struct Vuelo {
    id: String,
    altitud: u32,
}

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

fn obtener_altura(nodo: &Option<Box<Nodo>>) -> i32 {
    nodo.as_ref().map_or(0, |n| n.altura)
}

fn actualizar_altura(nodo: &mut Box<Nodo>) {
    nodo.altura = 1 + std::cmp::max(obtener_altura(&nodo.izquierdo), obtener_altura(&nodo.derecho));
}

fn obtener_balance(nodo: &Box<Nodo>) -> i32 {
    obtener_altura(&nodo.izquierdo) - obtener_altura(&nodo.derecho)
}

fn rotar_derecha(mut y: Box<Nodo>) -> Box<Nodo> {
    let mut x = y.izquierdo.take().expect("Error en rotación");
    y.izquierdo = x.derecho.take();
    actualizar_altura(&mut y);
    x.derecho = Some(y);
    actualizar_altura(&mut x);
    x
}

fn rotar_izquierda(mut x: Box<Nodo>) -> Box<Nodo> {
    let mut y = x.derecho.take().expect("Error en rotación");
    x.derecho = y.izquierdo.take();
    actualizar_altura(&mut x);
    y.izquierdo = Some(x);
    actualizar_altura(&mut y);
    y
}

fn balancear(mut nodo: Box<Nodo>) -> Box<Nodo> {
    let balance = obtener_balance(&nodo);
    if balance > 1 {
        if obtener_balance(nodo.izquierdo.as_ref().unwrap()) < 0 {
            nodo.izquierdo = Some(rotar_izquierda(nodo.izquierdo.take().unwrap()));
        }
        return rotar_derecha(nodo);
    }
    if balance < -1 {
        if obtener_balance(nodo.derecho.as_ref().unwrap()) > 0 {
            nodo.derecho = Some(rotar_derecha(nodo.derecho.take().unwrap()));
        }
        return rotar_izquierda(nodo);
    }
    nodo
}

fn insertar(nodo_opt: Option<Box<Nodo>>, vuelo: Vuelo) -> Box<Nodo> {
    let mut nodo = match nodo_opt {
        None => return Box::new(Nodo::nuevo(vuelo)),
        Some(mut n) => {
            if vuelo.altitud < n.vuelo.altitud {
                n.izquierdo = Some(insertar(n.izquierdo.take(), vuelo));
            } else {
                n.derecho = Some(insertar(n.derecho.take(), vuelo));
            }
            n
        }
    };
    actualizar_altura(&mut nodo);
    balancear(nodo)
}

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

fn extraer_maximo(mut nodo: Box<Nodo>) -> (Box<Nodo>, Option<Box<Nodo>>) {
    match nodo.derecho.take() {
        Some(der) => {
            let (max, nuevo_der) = extraer_maximo(der);
            nodo.derecho = nuevo_der;
            actualizar_altura(&mut nodo);
            (max, Some(nodo))
        }
        None => (nodo, None),
    }
}

fn eliminar_vuelo(nodo_opt: Option<Box<Nodo>>, altitud: u32) -> Option<Box<Nodo>> {
    let mut nodo = nodo_opt?;
    if altitud < nodo.vuelo.altitud {
        nodo.izquierdo = eliminar_vuelo(nodo.izquierdo.take(), altitud);
    } else if altitud > nodo.vuelo.altitud {
        nodo.derecho = eliminar_vuelo(nodo.derecho.take(), altitud);
    } else {
        if nodo.izquierdo.is_none() { return nodo.derecho; }
        if nodo.derecho.is_none() { return nodo.izquierdo; }
        let (predecesor, nueva_izq) = extraer_maximo(nodo.izquierdo.take().unwrap());
        nodo.vuelo = predecesor.vuelo;
        nodo.izquierdo = nueva_izq;
    }
    actualizar_altura(&mut nodo);
    Some(balancear(nodo))
}

fn vuelos_en_rango(nodo: &Option<Box<Nodo>>, min: u32, max: u32, conteo: &mut usize) {
    if let Some(n) = nodo {
        if n.vuelo.altitud >= min && n.vuelo.altitud <= max { *conteo += 1; }
        if n.vuelo.altitud > min { vuelos_en_rango(&n.izquierdo, min, max, conteo); }
        if n.vuelo.altitud < max { vuelos_en_rango(&n.derecho, min, max, conteo); }
    }
}

fn main() {
    let mut radar: Option<Box<Nodo>> = None;
    let datos = vec![("AV123", 5000), ("UA456", 3000), ("TA222", 3500), ("IB101", 2000), ("AF999", 4000), ("AM777", 6000)];

    for (id, alt) in datos {
        radar = Some(insertar(radar, Vuelo { id: id.to_string(), altitud: alt }));
    }

    println!("--- EJECUCIÓN MOTOR RADAR ---");
    if let Some(v) = buscar_vuelo(&radar, 3500) {
        println!("Localización exitosa: Vuelo {} a {} ft.", v.id, v.altitud);
    }

    let mut alerta = 0;
    vuelos_en_rango(&radar, 3000, 4500, &mut alerta);
    println!("Zona de Alerta: {} vuelos identificados.", alerta);

    println!("Procesando actualización de aterrizaje...");
    radar = eliminar_vuelo(radar, 3500);
    
    if radar.is_some() {
        println!("Estado final: Árbol AVL balanceado.");
    }
}
