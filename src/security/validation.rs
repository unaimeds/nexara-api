use regex::Regex;

pub fn validate_username(username: &str) -> bool {
    // check length
    if username.len() < 4 || username.len() > 16 {
        return false;
    }

    // check if username contains only alphanumeric characters
    if username.chars().any(|c| !c.is_alphanumeric()) {
        return false;
    }

    true
}

pub fn validate_password(password: &str) -> bool {
    // check length
    if password.len() < 8 || password.len() > 2048 {
        return false;
    }

    // check if contains at least one special character, three digits and three letters
    let digit_count = password.chars().filter(|c| c.is_ascii_digit()).count();
    let has_special = password.chars().any(|c| {
        c.is_ascii_punctuation() || "!@#$%^&*()-_=+[]{}|;:'\",.<>?/\\`~".contains(c)
    });

    if digit_count < 3 || !has_special {
        return false;
    }

    true
}

// based on https://github.com/Keats/validator/blob/master/validator/src/validation/email.rs
pub fn validate_email(email: &str) -> bool {
    // check if email is empty or doesn't contain '@'
    if email.is_empty() || !email.contains('@') {
        return false;
    }

    // split domain and user part
    let parts = email.split('@').collect::<Vec<_>>();
    let (user_part, domain_part) = (parts[0], parts[1]);

    // validate length of each part
    if user_part.len() > 64 || domain_part.len() > 255 {
        return false;
    }

    // check user part w/ regex
    let user_regex = Regex::new(r"^[a-zA-Z0-9.!#$%&'*+/=?^_`{|}~-]+\z").unwrap();
    if !user_regex.is_match(user_part) {
        return false;
    }

    // validate domain part
    let domain_regex = Regex::new(r"^[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?(?:\.[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?)*$").unwrap();
    if !domain_regex.is_match(domain_part) {
        return false;
    }
    
    true
}
