//! The core of forkstify: the catalog, the branch engine, the learned
//! layer, the sound and the services — everything but an interface.
//! Its modules stay public while the slices of 0033 move to the
//! frontier; the frontier then becomes its only public surface (0032).
pub mod albums;
pub mod backlog;
pub mod catalog;
pub mod config;
pub mod edit;
pub mod embed;
pub mod engine;
pub mod generate;
pub mod horizon;
pub mod git;
pub mod explore;
pub mod fork;
pub mod frontier;
pub mod import;
pub mod install;
pub mod journey;
pub mod discography;
pub mod doors;
pub mod learned;
pub mod library;
pub mod mb;
pub mod names;
pub mod patch;
#[cfg(target_os = "linux")]
pub mod mediakeys;
pub mod notice;
pub mod profile;
pub mod reach;
pub mod qualify;
pub mod reason;
pub mod releases;
pub mod screens;
pub mod search;
pub mod hub;
pub mod session;
pub mod setup;
pub mod sound;
pub mod store;
pub mod suggest;
pub mod sync;
pub mod timeline;
pub mod validate;
pub mod spotify;
pub mod spotify_tops;
