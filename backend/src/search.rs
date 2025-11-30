use crate::book::Book;

#[derive(Debug, Clone)]
pub struct SearchCriteria {
    pub title:    Option<String>,
    pub author:   Option<String>,
    pub category: Option<String>,
    pub year:     Option<i32>,
}

pub fn search_books(books: &[Book], criteria: &SearchCriteria) -> Vec<Book> {
    books
        .iter()
        .filter(|book| matches_criteria(book, criteria))
        .cloned()
        .collect()
}

fn matches_criteria(book: &Book, c: &SearchCriteria) -> bool {
    if let Some(ref title) = c.title {
        if !book.title.to_lowercase().contains(&title.to_lowercase()) {
            return false;
        }
    }

    if let Some(ref author) = c.author {
        if !book.author.to_lowercase().contains(&author.to_lowercase()) {
            return false;
        }
    }

    if let Some(ref category) = c.category {
        if !book
            .category
            .to_lowercase()
            .contains(&category.to_lowercase())
        {
            return false;
        }
    }

    if let Some(year) = c.year {
        if book.year != year {
            return false;
        }
    }
    true
}