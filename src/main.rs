/*
A C# to machine code compiler written in Rust by
    (Author Pseudonym)
    
    This is a summer project since I am currently (semi-)unemployed.
    Feel free to use this as you like, to edit, alter, play with, fix, improve etc.
*/

mod tokenize;
mod includes;
mod parser;
fn main() {

    let file_path = tokenize::CLI_FileInput();
    tokenize::Tokenize(file_path);

}
