//! Common test utilities and fixtures for integration tests.

pub mod conformance;
#[cfg(feature = "native")]
pub mod native_fixture;
pub mod vdom;
