//! Flux CLI — núcleo independente do produto Flux.
//!
//! A arquitetura segue um princípio simples: todo o conhecimento sobre o produto
//! está em módulos pequenos e com responsabilidades claras. O núcleo do agente
//! nunca conhece detalhes de terminal, modelos de IA ou plataforma — apenas
//! chama as implementações por traits.

pub mod agent;
pub mod cli;
pub mod config;
pub mod error;
pub mod permissions;
pub mod providers;
pub mod session;
pub mod tools;

pub use error::{FluxError, Result};
