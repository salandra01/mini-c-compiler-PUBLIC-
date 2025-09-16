/*
Parses text created by tokenize.rs
// TODO: ADD INFO ABOUT METHOD
*/

use crate::tokenize;
use crate::includes;

pub struct Parser {
    tokens: Vec<Token>,
    position: usize
}