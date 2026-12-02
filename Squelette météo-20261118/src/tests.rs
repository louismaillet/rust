use crate::{Ciel, alerte, decrit_ciel, que_porter, to_farenheit};

#[test]
fn test_decrit_ciel() {
    let b = decrit_ciel(Ciel::Brouillard);
    assert!(b.contains("░"));
    let n = decrit_ciel(Ciel::Nuageux);
    assert!(!n.contains("░"));
}

#[test]
fn test_conversion_farenheit() {
    let c = 0.0;
    let f = to_farenheit(c);
    assert!(f < 32.001, "{} trop grand", f);
    assert!(f > 31.999, "{} trop petit", f);
}

#[test]
fn test_que_porter() {
    let mut t = 30.0;
    assert_eq!(que_porter(t), "un T-shirt");
    t = 20.0;
    assert_eq!(que_porter(t), "une chemise");
    t = -15.0;
    assert_eq!(que_porter(t), "un anorak");
}

#[test]
fn test_alerte() {
    assert_eq!(false, alerte(Ciel::Clair));
    assert_eq!(true, alerte(Ciel::Pluie(15.0)));
}
