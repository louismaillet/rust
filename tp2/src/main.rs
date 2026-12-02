#[derive(Debug, Clone)]
struct Student {
    nom: String,
    prenom: String,
}

fn main () {
    let student1 = Student {
        nom: String::from("Doe"),
        prenom: String::from("John"),
    };

    let mut student2 = student1.clone();
    student2.prenom = String::from("Jane");
    println!("Student 1: {:?}", student1);
    println!("Student 2: {:?}", student2);
}