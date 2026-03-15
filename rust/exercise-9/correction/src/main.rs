fn main() {
    // Create a book using the create method
    let book = Book::create("Les Misérables", "Victor Hugo", 1862);

    // Display the summary with the summary method
    book.summary();
}

struct Book {
    title: String, 
    author: String,
    year: u32
}

impl Book {
    fn create(title: &str, author: &str, year: u32) -> Book {
        Book {
            title: title.to_string(),
            author: author.to_string(),
            year: year // same as just year
        }
    }

    fn summary(&self){
        println!("The book {} by {}, published in {}", self.title, self.author, self.year);
    }
}