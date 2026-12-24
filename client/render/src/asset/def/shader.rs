#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Shader {
    pub source: String
}

impl Shader {
    pub fn from_source(source: impl Into<String>) -> Self {
        Self {
            source: source.into()
        }
    }
}
