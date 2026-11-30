use argon2::{
    Argon2, PasswordHash,
    password_hash::{SaltString, rand_core::OsRng},
};
use rand::Rng;
use rust_decimal::Decimal;
use std::iter;
use validator::ValidationError;

#[allow(dead_code)]
#[inline]
pub fn random_string(limit: usize) -> String {
    iter::repeat(())
        .map(|_| rand::rng().sample(rand::distr::Alphanumeric))
        .map(char::from)
        .take(limit)
        .collect()
}

pub fn verify_password(password: &str, password_hash: &str) -> anyhow::Result<()> {
    let hash = PasswordHash::new(password_hash)
        .map_err(|e| anyhow::anyhow!("invalid password hash: {}", e))?;
    let result = hash.verify_password(&[&Argon2::default()], password);
    match result {
        Ok(_) => Ok(()),
        Err(_) => Err(anyhow::anyhow!("invalid password")),
    }
}

pub fn hash_password(password: &str) -> anyhow::Result<String> {
    let salt = SaltString::generate(&mut OsRng);
    Ok(PasswordHash::generate(Argon2::default(), password, &salt)
        .map_err(|e| anyhow::anyhow!("failed to generate password hash: {}", e))?
        .to_string())
}

pub fn validate_non_blank(val: &str) -> Result<(), ValidationError> {
    if val.trim().is_empty() {
        return Err(ValidationError::new("blank"));
    }
    Ok(())
}

pub fn validate_positive_decimal(val: &Decimal) -> Result<(), ValidationError> {
    if *val <= Decimal::ZERO {
        return Err(ValidationError::new("must_be_positive"));
    }
    Ok(())
}

pub fn validate_non_negative_decimal(val: &Decimal) -> Result<(), ValidationError> {
    if *val < Decimal::ZERO {
        return Err(ValidationError::new("must_be_non_negative"));
    }
    Ok(())
}

/// Validates gravity values stored as `DECIMAL(4,3)` (`0 < val < 10`).
pub fn validate_gravity_decimal(val: &Decimal) -> Result<(), ValidationError> {
    if *val <= Decimal::ZERO || *val >= Decimal::TEN {
        return Err(ValidationError::new("invalid_gravity_range"));
    }
    Ok(())
}

/// Validates percentage values stored as `DECIMAL(4,2)` (`0 <= val < 100`).
pub fn validate_percentage_decimal(val: &Decimal) -> Result<(), ValidationError> {
    if *val < Decimal::ZERO || *val >= Decimal::ONE_HUNDRED {
        return Err(ValidationError::new("invalid_percentage_range"));
    }
    Ok(())
}

/// Validates pH values stored as `DECIMAL(3,2)` (`0 <= val <= 9.99`).
pub fn validate_ph_decimal(val: &Decimal) -> Result<(), ValidationError> {
    let max_ph = Decimal::new(999, 2);
    if *val < Decimal::ZERO || *val > max_ph {
        return Err(ValidationError::new("invalid_ph_range"));
    }
    Ok(())
}

/// Validates temperature values stored as `DECIMAL(5,2)` (`-999.99 <= val <= 999.99`).
pub fn validate_temperature_decimal(val: &Decimal) -> Result<(), ValidationError> {
    let max_temp = Decimal::new(99999, 2);
    if *val < -max_temp || *val > max_temp {
        return Err(ValidationError::new("invalid_temperature_range"));
    }
    Ok(())
}

/// Validates carbonation volume stored as `DECIMAL(3,2)` (`0 <= val <= 9.99`).
pub fn validate_carbonation_decimal(val: &Decimal) -> Result<(), ValidationError> {
    let max_carb = Decimal::new(999, 2);
    if *val < Decimal::ZERO || *val > max_carb {
        return Err(ValidationError::new("invalid_carbonation_range"));
    }
    Ok(())
}

/// Validates sensory panel overall rating stored as `DECIMAL(3,1)` (`0 <= val <= 99.9`).
pub fn validate_sensory_rating_decimal(val: &Decimal) -> Result<(), ValidationError> {
    let max_rating = Decimal::new(999, 1);
    if *val < Decimal::ZERO || *val > max_rating {
        return Err(ValidationError::new("invalid_sensory_rating_range"));
    }
    Ok(())
}
