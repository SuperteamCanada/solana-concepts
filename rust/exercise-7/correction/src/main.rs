fn afficher_message(message: &str) {
    println!("Message: {}", message);
}

fn main() {
    let prenom = "Julien";

    let mut prenom_modifiable = prenom.to_string();
    prenom_modifiable.push_str(" is present!");

    // Display as String
    println!("{}", prenom_modifiable);

    // Display as &str
    afficher_message(prenom_modifiable.as_str());
}