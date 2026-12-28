//! O `windows-link` original usa `raw-dylib`, que no Rust GNU exige `dlltool` e
//! `as` (MinGW) instalados. O `link!` do `windows-targets` tem a mesma sintaxe e
//! já traz as bibliotecas de importação, então o projeto compila só com o Rust.
#![no_std]

pub use windows_targets::link;
