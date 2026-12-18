#[cfg(test)]
macro_rules! include_project_tests {
    ($path:literal) => {
        include!(concat!(env!("CARGO_MANIFEST_DIR"), "/", $path));
    };
}

pub mod app;
pub mod bootstrap;
pub mod config;
pub mod foundation;
pub mod http;
mod routes;
