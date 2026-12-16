use bimap::BiMap;

enum Token {
    Word(String),
    Space,
}

struct ModelMetadata {}

struct Model {
    metadata: ModelMetadata,
    vocabulary: BiMap<u64, Token>,
}
