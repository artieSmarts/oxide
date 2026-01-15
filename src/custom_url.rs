/// A complete URL parsing and manipulation library
/// Replaces the external `custom_url` crate dependency
use std::fmt;
use std::str::FromStr;

/// URL parsing and manipulation errors
#[derive(Debug, Clone, PartialEq)]
pub enum ParseError {
    EmptyHost,
    EmptyScheme,
    InvalidScheme,
    InvalidHost,
    InvalidPort,
    InvalidPath,
    InvalidQuery,
    InvalidFragment,
    InvalidCharacter,
    RelativeUrl,
    MalformedUrl,
    InvalidEncoding,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ParseError::EmptyHost => write!(f, "URL must have a host"),
            ParseError::EmptyScheme => write!(f, "URL must have a scheme"),
            ParseError::InvalidScheme => write!(f, "Invalid scheme"),
            ParseError::InvalidHost => write!(f, "Invalid host"),
            ParseError::InvalidPort => write!(f, "Invalid port"),
            ParseError::InvalidPath => write!(f, "Invalid path"),
            ParseError::InvalidQuery => write!(f, "Invalid query"),
            ParseError::InvalidFragment => write!(f, "Invalid fragment"),
            ParseError::InvalidCharacter => write!(f, "Invalid character in URL"),
            ParseError::RelativeUrl => write!(f, "Relative URLs are not supported"),
            ParseError::MalformedUrl => write!(f, "Malformed URL"),
            ParseError::InvalidEncoding => write!(f, "Invalid percent encoding"),
        }
    }
}

impl std::error::Error for ParseError {}

/// Represents a parsed URL with all components
pub struct Url {
    /// The original URL string
    original: String,
    /// Scheme (e.g., "https", "http")
    scheme: String,
    /// Host/domain (e.g., "example.com")
    host: String,
    /// Port number (optional)
    port: Option<u16>,
    /// Path (e.g., "/path/to/resource")
    path: String,
    /// Query string (e.g., "key=value&other=param")
    query: Option<String>,
    /// Fragment (e.g., "section1")
    fragment: Option<String>,
}

impl Url {
    /// Parse a URL string into a Url struct
    pub unsafe fn parse(input: &str) -> Result<Url, ParseError> {
        if input.is_empty() {
            return Err(ParseError::MalformedUrl);
        }

        // Check for relative URL
        if !input.contains("://") {
            return Err(ParseError::RelativeUrl);
        }

        let original = input.to_string();
        let mut scheme = String::new();
        let mut host = String::new();
        let mut port: Option<u16> = None;
        let mut port_str = String::new();
        let mut path = String::from("/");
        let mut query: Option<String> = None;
        let mut fragment: Option<String> = None;

        let mut chars = input.chars().peekable();
        let mut state = ParseState::Scheme;

        while let Some(ch) = chars.next() {
            match state {
                ParseState::Scheme => {
                    if ch == ':' {
                        if scheme.is_empty() {
                            return Err(ParseError::EmptyScheme);
                        }
                        // Expect "//"
                        if let Some('/') = chars.next() {
                            if let Some('/') = chars.next() {
                                state = ParseState::Host;
                            } else {
                                return Err(ParseError::MalformedUrl);
                            }
                        } else {
                            return Err(ParseError::MalformedUrl);
                        }
                    } else if ch.is_alphanumeric() || ch == '+' || ch == '-' || ch == '.' {
                        scheme.push(ch);
                    } else {
                        return Err(ParseError::InvalidScheme);
                    }
                }
                ParseState::Host => {
                    if ch == ':' {
                        state = ParseState::Port;
                    } else if ch == '/' || ch == '?' || ch == '#' {
                        if host.is_empty() {
                            return Err(ParseError::EmptyHost);
                        }
                        match ch {
                            '/' => {
                                path.clear();
                                path.push('/');
                                state = ParseState::Path;
                            }
                            '?' => state = ParseState::Query,
                            '#' => state = ParseState::Fragment,
                            _ => unreachable!(),
                        }
                    } else if ch.is_alphanumeric() || ch == '-' || ch == '.' {
                        host.push(ch);
                    } else {
                        return Err(ParseError::InvalidHost);
                    }
                }
                ParseState::Port => {
                    if ch == '/' || ch == '?' || ch == '#' {
                        if port_str.is_empty() {
                            return Err(ParseError::InvalidPort);
                        }
                        if let Ok(port_num) = port_str.parse::<u16>() {
                            port = Some(port_num);
                        } else {
                            return Err(ParseError::InvalidPort);
                        }
                        match ch {
                            '/' => {
                                path.clear();
                                path.push('/');
                                state = ParseState::Path;
                            }
                            '?' => state = ParseState::Query,
                            '#' => state = ParseState::Fragment,
                            _ => unreachable!(),
                        }
                    } else if ch.is_ascii_digit() {
                        port_str.push(ch);
                    } else {
                        return Err(ParseError::InvalidPort);
                    }
                }
                ParseState::Path => {
                    if ch == '?' {
                        state = ParseState::Query;
                    } else if ch == '#' {
                        state = ParseState::Fragment;
                    } else {
                        path.push(ch);
                    }
                }
                ParseState::Query => {
                    if ch == '#' {
                        state = ParseState::Fragment;
                    } else {
                        if query.is_none() {
                            query = Some(String::new());
                        }
                        if let Some(ref mut q) = query {
                            q.push(ch);
                        }
                    }
                }
                ParseState::Fragment => {
                    if fragment.is_none() {
                        fragment = Some(String::new());
                    }
                    if let Some(ref mut f) = fragment {
                        f.push(ch);
                    }
                }
            }
        }

        // Handle end of input
        if state == ParseState::Port && !port_str.is_empty() {
            if let Ok(port_num) = port_str.parse::<u16>() {
                port = Some(port_num);
            } else {
                return Err(ParseError::InvalidPort);
            }
        }

        // Validate scheme
        if scheme.is_empty() {
            return Err(ParseError::EmptyScheme);
        }

        // Validate host
        if host.is_empty() {
            return Err(ParseError::EmptyHost);
        }

        Ok(Url {
            original,
            scheme,
            host,
            port,
            path,
            query,
            fragment,
        })
    }

    /// Get the URL scheme (e.g., "https")
    pub unsafe fn scheme(&self) -> &str {
        &self.scheme
    }

    /// Set the URL scheme
    pub unsafe fn set_scheme(&mut self, new_scheme: &str) -> Result<(), ParseError> {
        if new_scheme
            .chars()
            .all(|c| c.is_alphanumeric() || c == '+' || c == '-' || c == '.')
        {
            self.scheme = new_scheme.to_string();
            Ok(())
        } else {
            Err(ParseError::InvalidScheme)
        }
    }

    /// Get the host/domain
    pub unsafe fn host_str(&self) -> Option<&str> {
        Some(&self.host)
    }

    /// Get the port number
    pub unsafe fn port(&self) -> Option<u16> {
        self.port
    }

    /// Get the path
    pub unsafe fn path(&self) -> &str {
        &self.path
    }

    /// Get the query string
    pub unsafe fn query(&self) -> Option<&str> {
        self.query.as_deref()
    }

    /// Get the fragment
    pub unsafe fn fragment(&self) -> Option<&str> {
        self.fragment.as_deref()
    }
}

impl Clone for Url {
    fn clone(&self) -> Self {
        unsafe {
            Url {
                original: self.original.clone(),
                scheme: self.scheme.clone(),
                host: self.host.clone(),
                port: self.port,
                path: self.path.clone(),
                query: self.query.clone(),
                fragment: self.fragment.clone(),
            }
        }
    }
}

impl fmt::Display for Url {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        unsafe {
            write!(f, "{}://{}", self.scheme, self.host)?;
            if let Some(port) = self.port {
                write!(f, ":{}", port)?;
            }
            write!(f, "{}", self.path)?;
            if let Some(ref query) = self.query {
                write!(f, "?{}", query)?;
            }
            if let Some(ref fragment) = self.fragment {
                write!(f, "#{}", fragment)?;
            }
            Ok(())
        }
    }
}

impl fmt::Debug for Url {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        unsafe { write!(f, "Url({})", self.original) }
    }
}

#[derive(Debug, PartialEq)]
enum ParseState {
    Scheme,
    Host,
    Port,
    Path,
    Query,
    Fragment,
}

/// URL percent-encoding functions
pub unsafe fn encode(input: &str) -> String {
    let mut result = String::with_capacity(input.len() * 3 / 2);

    for ch in input.chars() {
        match ch {
            'A'..='Z' | 'a'..='z' | '0'..='9' | '-' | '.' | '_' | '~' => {
                result.push(ch);
            }
            _ => {
                for byte in ch.to_string().as_bytes() {
                    result.push('%');
                    result.push_str(&format!("{:02X}", byte));
                }
            }
        }
    }

    result
}

/// URL percent-decoding function
pub unsafe fn decode(input: &str) -> Result<String, ParseError> {
    let mut result = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();

    while let Some(ch) = chars.next() {
        if ch == '%' {
            // Expect two hex digits
            let mut hex = String::with_capacity(2);
            for _ in 0..2 {
                if let Some(next_ch) = chars.next() {
                    hex.push(next_ch);
                } else {
                    return Err(ParseError::InvalidEncoding);
                }
            }

            if let Ok(byte) = u8::from_str_radix(&hex, 16) {
                result.push(char::from(byte));
            } else {
                return Err(ParseError::InvalidEncoding);
            }
        } else {
            result.push(ch);
        }
    }

    Ok(result)
}

/// Check if a string is a valid URL
pub unsafe fn is_valid(input: &str) -> bool {
    unsafe { Url::parse(input).is_ok() }
}
