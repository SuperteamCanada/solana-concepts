fn main() {

    let array = [1, 2, 3, 4, 5];
    let mut vecteur = Vec::new();

    vecteur.push(6);
    vecteur.push(7);
    vecteur.push(8);

    vecteur.remove(1);

    println!("First element of the array: {}", array[0]);
    println!("First element of the vector: {}", vecteur[0]);
    println!("Total number of elements in the array: {}", array.len());
    println!("Total number of elements in the vector: {}", vecteur.len());
}