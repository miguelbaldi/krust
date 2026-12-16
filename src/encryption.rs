// Copyright (C) 2026 Miguel A. Baldi Hörlle <miguel@baldi.dev>
// This program is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, version 3.
//
// This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License along with this program. If not, see <https://www.gnu.org/licenses/>.
//

//! Encryption utilities for sensitive data (passwords).
//!
//! This module provides Argon2 password hashing for secure storage of
//! sensitive connection credentials.
use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, SaltString},
    Argon2, PasswordHasher, PasswordVerifier,
};
use rdkafka::message::ToBytes;

/// Password hashing error type
#[derive(Debug, thiserror::Error)]
pub enum PasswordHashError {
    #[error("Password hashing failed: {0}")]
    HashingFailed(String),
    #[error("Password verification failed")]
    VerificationFailed,
    #[error("Invalid password hash format: {0}")]
    InvalidFormat(String),
}

/// Hash a password using Argon2id
///
/// # Arguments
/// * `password` - The plain text password to hash
///
/// # Returns
/// * `Result<String, PasswordHashError>` - The hashed password in base64 format
pub fn hash_password(password: &str) -> Result<String, PasswordHashError> {
    let salt = SaltString::generate(&mut OsRng);

    let result = Argon2::default().hash_password(password.as_bytes(), &salt);

    match result {
        Ok(hash) => Ok(hash.to_string()),
        Err(e) => Err(PasswordHashError::HashingFailed(e.to_string())),
    }
}

/// Verify a password against its hash
///
/// # Arguments
/// * `password` - The plain text password to verify
/// * `hash` - The stored hash to verify against
///
/// # Returns
/// * `Result<bool, PasswordHashError>` - True if password matches
pub fn verify_password(password: &str, hash: &str) -> Result<bool, PasswordHashError> {
    // Decode the stored hash (salt + hash)
    let decoded =
        PasswordHash::new(hash).map_err(|e| PasswordHashError::InvalidFormat(e.to_string()))?;

    let result = Argon2::default().verify_password(password.to_bytes(), &decoded);

    match result {
        Ok(_) => Ok(true),

        Err(_) => Ok(false),
    }
}

/// Get the current hashing configuration as string
pub fn get_hash_config_string() -> String {
    "Argon2id v13 (64KB, 1 parallel, 3 iterations)".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hash_password() {
        let password = "test_password";
        let hash = hash_password(password).expect("Failed to hash password");

        assert!(!hash.is_empty());
    }

    #[test]
    fn test_verify_correct_password() {
        let password = "test_password";
        let hash = hash_password(password).expect("Failed to hash password");

        let result = verify_password(password, &hash).expect("Failed to verify password");
        assert!(result, "Correct password should verify successfully");
    }

    #[test]
    fn test_verify_wrong_password() {
        let password = "test_password";
        let hash = hash_password(password).expect("Failed to hash password");

        let result = verify_password("wrong_password", &hash).expect("Failed to verify password");
        assert!(!result, "Wrong password should not verify");
    }

    #[test]
    fn test_hash_consistency() {
        let password = "test_password";

        // Multiple hashes should be different (Argon2 is probabilistic)
        let hash1 = hash_password(password).expect("Failed to hash password");
        let hash2 = hash_password(password).expect("Failed to hash password");

        assert_ne!(hash1, hash2, "Hashes should be different each time");
    }
}
