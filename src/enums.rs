#[derive(strum::Display)]
#[strum(serialize_all = "lowercase")]
pub enum Alignment {
    End,
}

#[derive(strum::Display)]
#[strum(serialize_all = "lowercase")]
pub enum Direction {
    Horizontal,
}

#[derive(strum::Display)]
#[strum(serialize_all = "lowercase")]
pub enum Modifier {
    Square,
}

#[derive(strum::Display)]
#[strum(serialize_all = "lowercase")]
pub enum Size {
    Sm,
}

#[derive(strum::Display)]
#[strum(serialize_all = "lowercase")]
pub enum Style {
    Outline,
}
