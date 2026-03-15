use rand::Rng;

pub fn generate_number() -> u32 {
    // Create a random number generator
    let mut rng = rand::thread_rng();

    // Generate a random number between 1 and 100 (inclusive)
    rng.gen_range(1..=100)
}
