#[derive(Debug, Clone, Copy)]
enum Sirop {
    Caramel,
    Noisette,
    Cacao,
    Vanille,
}

#[derive(Debug, Clone, Copy)]
enum TypeBoisson {
    The,
    Cafe { lait: bool, sirop: Option<Sirop> },
    Chocolat,
}

#[derive(Debug, Clone, Copy)]
struct Boisson {
    type_boisson: TypeBoisson,
    qte_sucre: u8,
    bio_equitable: bool,
}

impl Boisson {
    fn prix(self) -> u32 {
        let mut total = 40;

        if self.bio_equitable {
            total += 10;
        }

        match self.type_boisson {
            TypeBoisson::The => {}
            TypeBoisson::Chocolat => {
            }
            TypeBoisson::Cafe { lait, sirop } => {
                if lait {
                    total += 5;
                }
                if sirop.is_some() {
                    total += 10;
                }
            }
        }

        total
    }

    fn contient_lactose(self) -> bool {
        match self.type_boisson {
            TypeBoisson::Chocolat => true,
            TypeBoisson::Cafe { lait, .. } => lait,
            TypeBoisson::The => false,
        }
    }

    fn est_sucree(self) -> bool {
        if self.qte_sucre > 0 {
            return true;
        }
        match self.type_boisson {
            TypeBoisson::Chocolat => return true,
            TypeBoisson::The => return false,
            TypeBoisson::Cafe { sirop,.. } => return sirop.is_some(),
            }
        }
    }

    fn afficher(self) {
        print!("Vous avez commandé ");

        match self.type_boisson {
            TypeBoisson::The => print!("un thé"),
            TypeBoisson::Chocolat => print!("un chocolat"),
            TypeBoisson::Cafe { lait, sirop } => {
                if lait {
                    print!("un café avec du lait");
                } else {
                    print!("un café sans lait");
                }
                match sirop {
                    None => {}
                    Some(Sirop::Caramel) => print!(" et du sirop de caramel"),
                    Some(Sirop::Noisette) => print!(" et du sirop de noisette"),
                    Some(Sirop::Cacao) => print!(" et du sirop de cacao"),
                    Some(Sirop::Vanille) => print!(" et du sirop de vanille"),
                }                
            }
        }

        if self.bio_equitable {
            print!(" (bio et équitable)");
        }
        println!(".");

        if self.contient_lactose() {
            println!("  -> Contient du lactose.");
        }

        if self.est_sucree() {
            println!("  -> Boisson sucrée (sucre ajouté : {}).", self.qte_sucre);
        } else {
            println!("  -> Boisson non sucrée.");
        }

        println!("  -> Prix total : {} IUThunes.\n", self.prix());
    }
}

fn main() {
    let boisson1 = Boisson {
        type_boisson: TypeBoisson::The,
        qte_sucre: 0,
        bio_equitable: true,
    };

    let boisson2 = Boisson {
        type_boisson: TypeBoisson::Cafe {
            lait: true,
            sirop: Some(Sirop::Caramel),
        },
        qte_sucre: 0, // Sera quand même marquée sucrée à cause du sirop
        bio_equitable: false,
    };

    let boisson3 = Boisson {
        type_boisson: TypeBoisson::Chocolat,
        qte_sucre: 120,
        bio_equitable: true,
    };

    boisson1.afficher();
    boisson2.afficher();
    boisson3.afficher();
}