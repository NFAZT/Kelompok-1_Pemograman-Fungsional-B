use crate::book::Book;
use std::sync::Arc;

#[derive(Debug)]
pub struct SearchCriteria {
    pub title: Option<String>,
    pub author: Option<String>,
    pub category: Option<String>,
    pub year: Option<i32>,
}

pub fn search_books(books: Vec<Book>, criteria: Arc<SearchCriteria>) -> Vec<Book> {
    books
        .into_iter()
        .filter(|book| matches_title(book, &criteria.title))
        .filter(|book| matches_author(book, &criteria.author))
        .filter(|book| matches_category(book, &criteria.category))
        .filter(|book| matches_year(book, criteria.year))
        .collect()
}

fn matches_title(book: &Book, title: &Option<String>) -> bool {
    matches_optional_str(&book.title, title)
}

fn matches_author(book: &Book, author: &Option<String>) -> bool {
    matches_optional_str(&book.author, author)
}

fn matches_category(book: &Book, category: &Option<String>) -> bool {
    matches_optional_str(&book.category, category)
}

fn matches_year(book: &Book, year: Option<i32>) -> bool {
    match year {
        Some(y) => book.year == y,
        None => true,
    }
}

fn matches_optional_str(field: &str, pattern: &Option<String>) -> bool {
    match pattern {
        Some(p) => contains_case_insensitive(field, p),
        None => true,
    }
}

fn contains_case_insensitive(text: &str, query: &str) -> bool {
    text.to_lowercase().contains(&query.to_lowercase())
}