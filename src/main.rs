use crate::app::App;

mod services;
mod models;
mod database;
mod components;
mod app;

fn main() { dioxus::launch(App); }