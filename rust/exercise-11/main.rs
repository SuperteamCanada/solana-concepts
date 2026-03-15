#[derive(Debug)]
// TODO: Declare the Transport enum here

struct Trip {
    destination: String,
    // TODO: Add the mode field
}

fn main() {
    let trip = Trip {
        destination: String::from("Paris"),
        // TODO: Add the mode field
    };

    println!("Trip to {} using {:?}", trip.destination, trip.mode);
}