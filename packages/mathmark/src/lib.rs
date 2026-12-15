//! This crate contains the shared MathMark application.

#[path = "main.rs"]
mod app;

pub use app::{App, Echo, Hero, Navbar, Route, views};
