mod config;
mod book;
mod search;
mod member;
mod loan;

use axum::{
    extract::{Path, Query, State},
    routing::{delete, get, post},
    Json, Router,
};
use chrono::{NaiveDate, NaiveDateTime, Utc};
use futures::future::join_all;
use serde::Deserialize;
use sea_orm::{ActiveModelTrait, DatabaseConnection, EntityTrait, Set};
use std::{net::SocketAddr, sync::Arc};
use tower_http::cors::{Any, CorsLayer};

use crate::book::{ActiveModel as BookActiveModel, Book, Entity as BookEntity};
use crate::config::create_pool;
use crate::loan::{ActiveModel as LoanActiveModel, Loan, NewLoan};
use crate::loan::Entity as LoanEntity;
use crate::member::{ActiveModel as MemberActiveModel, Member, NewMember};
use crate::member::Entity as MemberEntity;
use crate::search::{search_books, SearchCriteria};

#[derive(Clone)]
struct AppState {
    pool: DatabaseConnection,
}

fn error_loan(book_id: i32, member_id: i32) -> Loan {
    let now: NaiveDateTime = Utc::now().naive_utc();
    Loan {
        id: -1,
        book_id,
        member_id,
        borrowed_at: now,
        due_at: now,
        returned_at: None,
    }
}

async fn health_check() -> &'static str {
    "OK - Sudut Buku"
}

async fn list_books(State(state): State<AppState>) -> Json<Vec<Book>> {
    let result = BookEntity::find().all(&state.pool).await;
    match result {
        Ok(books) => Json(books),
        Err(e) => {
            eprintln!("DB error on list_books: {e}");
            Json(Vec::new())
        }
    }
}

async fn create_book(
    State(state): State<AppState>,
    Json(payload): Json<crate::book::NewBook>,
) -> Json<Book> {
    let active = BookActiveModel {
        title: Set(payload.title),
        author: Set(payload.author),
        category: Set(payload.category),
        year: Set(payload.year),
        total_copies: Set(payload.total_copies),
        available_copies: Set(payload.total_copies),
        ..Default::default()
    };

    let inserted = active.insert(&state.pool).await;
    match inserted {
        Ok(book) => Json(book),
        Err(e) => {
            eprintln!("DB error on create_book: {e}");
            Json(Book {
                id: -1,
                title: String::from("ERROR"),
                author: String::new(),
                category: String::new(),
                year: 0,
                total_copies: 0,
                available_copies: 0,
            })
        }
    }
}

async fn delete_book(
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> Json<bool> {
    let result = BookEntity::delete_by_id(id).exec(&state.pool).await;
    match result {
        Ok(res) => Json(res.rows_affected > 0),
        Err(e) => {
            eprintln!("DB error on delete_book: {e}");
            Json(false)
        }
    }
}

#[derive(Deserialize)]
struct SearchParams {
    title: Option<String>,
    author: Option<String>,
    category: Option<String>,
    year: Option<i32>,
}

async fn search_handler(
    State(state): State<AppState>,
    Query(params): Query<SearchParams>,
) -> Json<Vec<Book>> {
    let books_snapshot = match BookEntity::find().all(&state.pool).await {
        Ok(books) => books,
        Err(e) => {
            eprintln!("DB error on search_handler (load books): {e}");
            return Json(Vec::new());
        }
    };

    let criteria = Arc::new(SearchCriteria {
        title: params.title,
        author: params.author,
        category: params.category,
        year: params.year,
    });

    let len = books_snapshot.len();
    if len == 0 {
        return Json(Vec::new());
    }

    let cores = num_cpus::get();
    let workers = cores.min(len);
    let chunk_size = (len + workers - 1) / workers;

    let tasks: Vec<_> = books_snapshot
        .chunks(chunk_size)
        .map(|chunk| {
            let chunk_vec: Vec<Book> = chunk.to_vec();
            let criteria_clone = criteria.clone();
            tokio::spawn(async move { search_books(chunk_vec, criteria_clone) })
        })
        .collect();

    let results: Vec<Book> = join_all(tasks)
        .await
        .into_iter()
        .filter_map(Result::ok)
        .flat_map(|partial| partial.into_iter())
        .collect();

    Json(results)
}

async fn list_members(State(state): State<AppState>) -> Json<Vec<Member>> {
    let result = MemberEntity::find().all(&state.pool).await;
    match result {
        Ok(members) => Json(members),
        Err(e) => {
            eprintln!("DB error on list_members: {e}");
            Json(Vec::new())
        }
    }
}

async fn create_member(
    State(state): State<AppState>,
    Json(payload): Json<NewMember>,
) -> Json<Member> {
    let active = MemberActiveModel {
        name: Set(payload.name),
        email: Set(payload.email),
        ..Default::default()
    };

    let inserted = active.insert(&state.pool).await;
    match inserted {
        Ok(member) => Json(member),
        Err(e) => {
            eprintln!("DB error on create_member: {e}");
            let now = Utc::now().naive_utc();
            Json(Member {
                id: -1,
                name: String::from("ERROR"),
                email: String::new(),
                joined_at: now,
            })
        }
    }
}

async fn delete_member(
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> Json<bool> {
    let result = MemberEntity::delete_by_id(id).exec(&state.pool).await;
    match result {
        Ok(res) => Json(res.rows_affected > 0),
        Err(e) => {
            eprintln!("DB error on delete_member: {e}");
            Json(false)
        }
    }
}

async fn list_loans(State(state): State<AppState>) -> Json<Vec<Loan>> {
    let result = LoanEntity::find().all(&state.pool).await;
    match result {
        Ok(loans) => Json(loans),
        Err(e) => {
            eprintln!("DB error on list_loans: {e}");
            Json(Vec::new())
        }
    }
}

async fn create_loan(
    State(state): State<AppState>,
    Json(payload): Json<NewLoan>,
) -> Json<Loan> {
    let parsed = NaiveDate::parse_from_str(&payload.due_date, "%Y-%m-%d");
    let date = match parsed {
        Ok(date) => date,
        Err(e) => {
            eprintln!("Validation error: gagal parse due_date '{}' : {e}", payload.due_date);
            return Json(error_loan(payload.book_id, payload.member_id));
        }
    };

    let today = Utc::now().date_naive();
    if date < today {
        eprintln!(
            "Validation error: due_date {} lebih kecil dari hari ini {}",
            date, today
        );
        return Json(error_loan(payload.book_id, payload.member_id));
    }

    let due_naive = date
        .and_hms_opt(0, 0, 0)
        .unwrap_or_else(|| NaiveDateTime::new(today, NaiveDateTime::MIN.time()));

    let book_opt = BookEntity::find_by_id(payload.book_id)
        .one(&state.pool)
        .await;

    let book = match book_opt {
        Ok(Some(book)) => book,
        Ok(None) => {
            eprintln!("Book not found for id {}", payload.book_id);
            return Json(error_loan(payload.book_id, payload.member_id));
        }
        Err(e) => {
            eprintln!("DB error on select book: {e}");
            return Json(error_loan(payload.book_id, payload.member_id));
        }
    };

    if book.available_copies <= 0 {
        eprintln!("Stok buku habis untuk book_id={}", payload.book_id);
        return Json(error_loan(payload.book_id, payload.member_id));
    }

    let loan_active = LoanActiveModel {
        book_id: Set(payload.book_id),
        member_id: Set(payload.member_id),
        due_at: Set(due_naive),
        ..Default::default()
    };

    let inserted_loan = loan_active.insert(&state.pool).await;
    let loan = match inserted_loan {
        Ok(loan) => loan,
        Err(e) => {
            eprintln!("DB error on insert loan: {e}");
            return Json(error_loan(payload.book_id, payload.member_id));
        }
    };

    let book_active = BookActiveModel {
        id: Set(book.id),
        available_copies: Set(book.available_copies - 1),
        title: Set(book.title),
        author: Set(book.author),
        category: Set(book.category),
        year: Set(book.year),
        total_copies: Set(book.total_copies),
    };

    if let Err(e) = book_active.update(&state.pool).await {
        eprintln!("DB error on update available_copies: {e}");
    }

    Json(loan)
}

async fn return_loan(
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> Json<bool> {
    let loan_opt = LoanEntity::find_by_id(id).one(&state.pool).await;
    let loan = match loan_opt {
        Ok(Some(loan)) => loan,
        Ok(None) => {
            eprintln!("Loan not found for id {}", id);
            return Json(false);
        }
        Err(e) => {
            eprintln!("DB error on select loan: {e}");
            return Json(false);
        }
    };

    let now = Utc::now().naive_utc();

    let loan_active = LoanActiveModel {
        id: Set(loan.id),
        book_id: Set(loan.book_id),
        member_id: Set(loan.member_id),
        borrowed_at: Set(loan.borrowed_at),
        due_at: Set(loan.due_at),
        returned_at: Set(Some(now)),
    };

    if let Err(e) = loan_active.update(&state.pool).await {
        eprintln!("DB error on update returned_at: {e}");
        return Json(false);
    }

    let book_opt = BookEntity::find_by_id(loan.book_id)
        .one(&state.pool)
        .await;

    let book = match book_opt {
        Ok(Some(book)) => book,
        Ok(None) => {
            eprintln!("Book not found for id {}", loan.book_id);
            return Json(false);
        }
        Err(e) => {
            eprintln!("DB error on select book for return: {e}");
            return Json(false);
        }
    };

    let book_active = BookActiveModel {
        id: Set(book.id),
        title: Set(book.title),
        author: Set(book.author),
        category: Set(book.category),
        year: Set(book.year),
        total_copies: Set(book.total_copies),
        available_copies: Set(book.available_copies + 1),
    };

    if let Err(e) = book_active.update(&state.pool).await {
        eprintln!("DB error on update available_copies (return): {e}");
        return Json(false);
    }

    Json(true)
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let pool = create_pool().await;
    println!("Connected to database");

    let state = AppState { pool };

    let app = Router::new()
        .route("/health", get(health_check))
        .route("/books", get(list_books).post(create_book))
        .route("/books/:id", delete(delete_book))
        .route("/members", get(list_members).post(create_member))
        .route("/members/:id", delete(delete_member))
        .route("/loans", get(list_loans).post(create_loan))
        .route("/loans/:id/return", post(return_loan))
        .route("/search", get(search_handler))
        .with_state(state)
        .layer(cors);

    let addr = SocketAddr::from(([127, 0, 0, 1], 8000));
    println!("Backend running at http://{addr}");

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("failed to bind address");

    axum::serve(listener, app)
        .await
        .expect("server error");
}