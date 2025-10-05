use rayon::prelude::*;
use html5ever::driver::parse_document;
use markup5ever_rcdom::{Handle, NodeData, RcDom};
use html5ever::tendril::TendrilSink;
use html5ever::tree_builder::{TreeBuilder, TreeBuilderOpts};
use html5ever::ParseOpts;

/// Represents a DOM attribute with a name and value.
#[derive(Debug, Clone, PartialEq)]
pub struct Attribute {
    pub name: String,
    pub value: String,
}

/// Represents a DOM node.
#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    Element(Element),
    Text(String),
}

/// Represents a DOM element with a tag name, attributes, and children.
#[derive(Debug, Clone, PartialEq)]
pub struct Element {
    pub tag_name: String,
    pub attributes: Vec<Attribute>,
    pub children: Vec<Node>,
}

/// Represents a DOM document.
#[derive(Debug, Clone, PartialEq)]
pub struct Document {
    pub root: Element,
}

/// Error type for HTML parsing.
#[derive(Debug)]
pub enum ParseError {
    Html5everError(String),
    InvalidDocument(String),
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            ParseError::Html5everError(msg) => write!(f, "HTML5ever error: {}", msg),
            ParseError::InvalidDocument(msg) => write!(f, "Invalid document: {}", msg),
        }
    }
}

impl std::error::Error for ParseError {}

/// Parses an HTML string into a DOM Document.
pub fn parse_html(html: &str) -> Result<Document, ParseError> {
    println!("Debug: Starting HTML parsing, input length: {}", html.len());
    println!("Debug: Creating RcDom...");
    let dom_result = RcDom::default();
    println!("Debug: RcDom created successfully");
    println!("Debug: Calling parse_document...");
    let parser = parse_document(dom_result, ParseOpts::default());
    println!("Debug: Parser created, calling from_utf8...");
    let dom = parser
        .from_utf8()
        .read_from(&mut html.as_bytes())
        .map_err(|e| ParseError::Html5everError(format!("{:?}", e)))?;
    println!("Debug: Parsing completed successfully");

    let root_handle = dom.document;
    let root_element = build_element_from_handle(&root_handle)?;

    Ok(Document { root: root_element })
}

fn build_element_from_handle(handle: &Handle) -> Result<Element, ParseError> {
    match &handle.data {
        NodeData::Document => {
            // The document node, find the html element
            let html_element = handle.children.borrow().iter()
                .find(|child| matches!(child.data, NodeData::Element { .. }))
                .cloned()
                .ok_or_else(|| ParseError::InvalidDocument("No html element found".to_string()))?;
            build_element_from_handle(&html_element)
        }
        NodeData::Element { name, attrs, .. } => {
            let tag_name = name.local.as_ref().to_string();
            let attributes = attrs.borrow().iter()
                .map(|attr| Attribute {
                    name: attr.name.local.as_ref().to_string(),
                    value: attr.value.as_ref().to_string(),
                })
                .collect();
            let children = handle.children.borrow().iter()
                .map(|child| build_node_from_handle(child))
                .collect::<Result<Vec<_>, _>>()?;
            Ok(Element { tag_name, attributes, children })
        }
        _ => Err(ParseError::InvalidDocument("Expected element node".to_string())),
    }
}

fn build_node_from_handle(handle: &Handle) -> Result<Node, ParseError> {
    match &handle.data {
        NodeData::Element { .. } => {
            let element = build_element_from_handle(handle)?;
            Ok(Node::Element(element))
        }
        NodeData::Text { contents } => {
            Ok(Node::Text(contents.borrow().as_ref().to_string()))
        }
        _ => {
            // Skip other nodes like comments for now
            Err(ParseError::InvalidDocument("Unsupported node type".to_string()))
        }
    }
}