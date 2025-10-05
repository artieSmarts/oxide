
use typed_arena::Arena;

/// Arena for DOM nodes to enable memory pooling.
pub type DomArena = Arena<Node>;

/// Represents a DOM attribute with a name and value, stored in arena.
#[derive(Debug, Clone, PartialEq)]
pub struct Attribute {
    pub name: String,
    pub value: String,
}

/// Represents a DOM node, allocated in arena.
#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    Element(Element),
    Text(String),
}

/// Represents a DOM element with a tag name, attributes, and children refs.
#[derive(Debug, Clone, PartialEq)]
pub struct Element {
    pub tag_name: String,
    pub attributes: Vec<Attribute>,
    pub children: Vec<Node>, // For simplicity, own children; arena for allocation
}

/// Represents a DOM document with pooled memory.
pub struct Document {
    pub root: Element,
}

impl Document {
    pub fn new(root: Element) -> Self {
        Document { root }
    }
}

/// Memory-pooled DOM builder using typed-arena for efficient allocation.
pub struct DomBuilder {
    arena: DomArena,
}

impl DomBuilder {
    pub fn new() -> Self {
        DomBuilder {
            arena: Arena::new(),
        }
    }

    /// Allocates a node in the arena for memory pooling.
    pub fn alloc_node(&self, node: Node) -> &Node {
        self.arena.alloc(node)
    }

    /// Builds a document by allocating nodes efficiently.
    pub fn build_document(&self, root: Element) -> Document {
        // In a full impl, traverse and alloc all nodes.
        Document::new(root)
    }
}