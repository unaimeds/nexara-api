use rand::{distr::Alphanumeric, Rng};

pub fn random_string(len: usize) -> String {
    rand::rng()
        .sample_iter(&Alphanumeric)
        .take(len)
        .map(char::from)
        .collect()
}

pub fn random_number(from: usize, to: usize) -> usize {
    rand::rng().random_range(from..to)
}
