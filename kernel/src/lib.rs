use std::collections::{HashMap, VecDeque};
use url::Url;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavigationEntry { pub url: String, pub title: String }
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NavigationError { InvalidUrl, UnsupportedScheme, BlockedScheme }

pub struct BreeKernel { history: VecDeque<NavigationEntry>, cursor: usize }
impl BreeKernel {
    pub fn new() -> Self { Self { history: VecDeque::new(), cursor: 0 } }
    pub fn navigate(&mut self, input: &str) -> Result<&NavigationEntry, NavigationError> {
        let normalized = if input.contains("://") { input.to_string() } else { format!("https://{}", input) };
        let parsed = Url::parse(&normalized).map_err(|_| NavigationError::InvalidUrl)?;
        match parsed.scheme() { "http" | "https" | "file" => {}, "about" => return Err(NavigationError::BlockedScheme), _ => return Err(NavigationError::UnsupportedScheme) }
        while self.history.len() > self.cursor { self.history.pop_back(); }
        self.history.push_back(NavigationEntry { url: parsed.to_string(), title: String::new() });
        self.cursor = self.history.len();
        Ok(self.history.back().unwrap())
    }
    pub fn current(&self) -> Option<&NavigationEntry> { self.history.get(self.cursor.saturating_sub(1)) }
    pub fn can_go_back(&self) -> bool { self.cursor > 1 }
    pub fn can_go_forward(&self) -> bool { self.cursor < self.history.len() }
    pub fn back(&mut self) -> Option<&NavigationEntry> { if self.can_go_back() { self.cursor -= 1; self.current() } else { None } }
    pub fn forward(&mut self) -> Option<&NavigationEntry> { if self.can_go_forward() { self.cursor += 1; self.current() } else { None } }
    pub fn history(&self) -> impl Iterator<Item = &NavigationEntry> { self.history.iter() }
}
impl Default for BreeKernel { fn default() -> Self { Self::new() } }

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Node { Element(Element), Text(String) }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Element { pub tag: String, pub attrs: HashMap<String, String>, pub children: Vec<Node> }
impl Element { fn new(tag: String, attrs: HashMap<String, String>) -> Self { Self { tag, attrs, children: Vec::new() } } }

pub fn parse_html(source: &str) -> Node {
    let mut roots = Vec::new();
    let mut stack: Vec<Element> = Vec::new();
    let mut pos = 0;
    while pos < source.len() {
        let rest = &source[pos..];
        if let Some(open) = rest.find('<') {
            if open > 0 { push_node(&mut roots, &mut stack, Node::Text(clean_text(&rest[..open]))); }
            let start = pos + open;
            if let Some(close) = source[start..].find('>') {
                let raw = source[start + 1..start + close].trim();
                if raw.starts_with('!') || raw.starts_with('?') { pos = start + close + 1; continue; }
                if raw.starts_with('/') {
                    let closing = raw[1..].split_whitespace().next().unwrap_or("").to_ascii_lowercase();
                    if let Some(index) = stack.iter().rposition(|element| element.tag == closing) {
                        while stack.len() > index {
                            if let Some(done) = stack.pop() { push_node(&mut roots, &mut stack, Node::Element(done)); }
                        }
                    }
                }
                else { let self_close = raw.ends_with('/'); let (tag, attrs) = parse_tag(raw.trim_end_matches('/').trim()); stack.push(Element::new(tag, attrs)); if self_close { if let Some(done) = stack.pop() { push_node(&mut roots, &mut stack, Node::Element(done)); } } }
                pos = start + close + 1;
            } else { push_node(&mut roots, &mut stack, Node::Text(clean_text(rest))); break; }
        } else { push_node(&mut roots, &mut stack, Node::Text(clean_text(rest))); break; }
    }
    while let Some(done) = stack.pop() { push_node(&mut roots, &mut stack, Node::Element(done)); }
    Node::Element(Element { tag: "document".into(), attrs: HashMap::new(), children: roots })
}
fn clean_text(value: &str) -> String { let normalized=value.split_whitespace().collect::<Vec<_>>().join(" "); decode_entities(&normalized) }
fn decode_entities(value: &str) -> String { value.replace("&amp;","&").replace("&lt;","<").replace("&gt;",">").replace("&quot;","\"").replace("&#39;","'").replace("&nbsp;"," ") }
fn push_node(roots: &mut Vec<Node>, stack: &mut Vec<Element>, node: Node) { if let Some(parent) = stack.last_mut() { parent.children.push(node); } else { roots.push(node); } }
fn parse_tag(raw: &str) -> (String, HashMap<String, String>) {
    let mut tokens=Vec::new(); let mut current=String::new(); let mut quote=None;
    for ch in raw.chars() { if let Some(mark)=quote { current.push(ch); if ch==mark { quote=None; } } else if ch=='\'' || ch=='"' { current.push(ch); quote=Some(ch); } else if ch.is_whitespace() { if !current.is_empty() { tokens.push(std::mem::take(&mut current)); } } else { current.push(ch); } }
    if !current.is_empty() { tokens.push(current); }
    let tag=tokens.first().map(|v| v.to_ascii_lowercase()).unwrap_or_else(||"div".into()); let mut attrs=HashMap::new();
    for part in tokens.into_iter().skip(1) { if let Some(eq)=part.find('=') { let key=part[..eq].to_ascii_lowercase(); let value=part[eq+1..].trim_matches(['"','\'']); attrs.insert(key,value.to_string()); } else { attrs.insert(part.to_ascii_lowercase(),String::new()); } }
    (tag,attrs)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Style { pub display: Display, pub color: Color, pub background: Color, pub font_size: u32, pub margin: u32, pub padding: u32 }
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Display { Block, Inline, None }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Color(pub u8, pub u8, pub u8, pub u8);
impl Default for Style { fn default() -> Self { Self { display: Display::Block, color: Color(30,30,35,255), background: Color(255,255,255,255), font_size: 16, margin: 0, padding: 0 } } }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rule { pub selector: String, pub declarations: HashMap<String, String> }
pub fn parse_css(source: &str) -> Vec<Rule> { source.split('}').filter_map(|part| { let (selector, body) = part.split_once('{')?; let declarations = body.split(';').filter_map(|d| { let (k,v) = d.split_once(':')?; Some((k.trim().to_ascii_lowercase(), v.trim().to_string())) }).collect(); Some(Rule { selector: selector.trim().to_ascii_lowercase(), declarations }) }).collect() }
pub fn collect_styles(node: &Node, output: &mut String) { match node { Node::Text(_) => {}, Node::Element(element) => { if element.tag == "style" { for child in &element.children { if let Node::Text(text) = child { output.push_str(text); } } } for child in &element.children { collect_styles(child, output); } } } }
pub fn style_for(element: &Element, rules: &[Rule]) -> Style { let mut style = Style::default(); for rule in rules { for selector in rule.selector.split(',') { if selector_matches(selector.trim(), element) { apply_declarations(&mut style, &rule.declarations); } } } if let Some(inline) = element.attrs.get("style") { let inline_rules = parse_css(&format!("* {{{}}}", inline)); for rule in inline_rules { apply_declarations(&mut style, &rule.declarations); } } if matches!(element.tag.as_str(), "span"|"a"|"strong"|"em") { style.display = Display::Inline; } if matches!(element.tag.as_str(), "script"|"style"|"head") { style.display = Display::None; } style }
fn selector_matches(selector: &str, element: &Element) -> bool { let selector = selector.rsplit_once(' ').map(|(_,x)| x).unwrap_or(selector); if let Some(id) = selector.strip_prefix('#') { return element.attrs.get("id").map(|v| v == id).unwrap_or(false); } if let Some(class) = selector.strip_prefix('.') { return element.attrs.get("class").map(|v| v.split_whitespace().any(|x| x == class)).unwrap_or(false); } selector == "*" || selector == element.tag }
fn apply_declarations(style: &mut Style, declarations: &HashMap<String,String>) { for (key,value) in declarations { match key.as_str() { "display" => style.display = match value.as_str() { "none" => Display::None, "inline" => Display::Inline, _ => Display::Block }, "color" => if let Some(c) = parse_color(value) { style.color = c }, "background"|"background-color" => if let Some(c) = parse_color(value) { style.background = c }, "font-size" => if let Some(v) = value.strip_suffix("px").and_then(|v| v.parse().ok()) { style.font_size = v }, "margin" => if let Some(v) = value.strip_suffix("px").and_then(|v| v.parse().ok()) { style.margin = v }, "padding" => if let Some(v) = value.strip_suffix("px").and_then(|v| v.parse().ok()) { style.padding = v }, _ => {} } } }
fn parse_color(value: &str) -> Option<Color> { let named = match value { "black" => Some((0,0,0)), "white" => Some((255,255,255)), "red" => Some((220,40,50)), "green" => Some((30,150,80)), "blue" => Some((40,90,210)), _ => None }; if let Some((r,g,b)) = named { return Some(Color(r,g,b,255)); } let hex = value.strip_prefix('#')?; if hex.len() == 6 { Some(Color(u8::from_str_radix(&hex[0..2],16).ok()?,u8::from_str_radix(&hex[2..4],16).ok()?,u8::from_str_radix(&hex[4..6],16).ok()?,255)) } else { None } }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayoutBox { pub x: i32, pub y: i32, pub width: u32, pub height: u32, pub style: Style, pub text: Option<String>, pub children: Vec<LayoutBox> }
pub fn layout(root: &Node, rules: &[Rule], width: u32) -> LayoutBox { let style = Style::default(); let mut box_root = LayoutBox { x: 0, y: 0, width, height: 0, style, text: None, children: Vec::new() }; if let Node::Element(element) = root { let mut y = 0; for child in &element.children { let child_box = layout_node(child, rules, 0, y, width); y += child_box.height as i32; if !matches!(child_box.style.display, Display::None) { box_root.children.push(child_box); } } box_root.height = y.max(0) as u32; } box_root }
fn layout_node(node: &Node, rules: &[Rule], x: i32, y: i32, width: u32) -> LayoutBox { match node { Node::Text(text) => { let lines = (text.chars().count() as u32 * 8 / width.max(1)).max(1); LayoutBox { x, y, width, height: lines * 20, style: Style::default(), text: Some(text.clone()), children: Vec::new() } }, Node::Element(element) => { let style = style_for(element, rules); let inner_x = x + style.margin as i32 + style.padding as i32; let inner_width = width.saturating_sub((style.margin + style.padding) * 2); let mut cursor = y + style.margin as i32 + style.padding as i32; let mut children = Vec::new(); for child in &element.children { let child_box = layout_node(child, rules, inner_x, cursor, inner_width); if !matches!(child_box.style.display, Display::None) { cursor += child_box.height as i32; children.push(child_box); } } let own = if children.is_empty() { 20 } else { (cursor - y + style.padding as i32 + style.margin as i32).max(20) }; LayoutBox { x, y, width, height: own as u32, style, text: None, children } } } }

pub enum PaintCommand { Fill { x: i32, y: i32, width: u32, height: u32, color: Color }, Text { x: i32, y: i32, value: String, color: Color, size: u32 } }
pub fn paint_tree(tree: &LayoutBox, commands: &mut Vec<PaintCommand>) { if tree.style.background.3 > 0 { commands.push(PaintCommand::Fill { x: tree.x, y: tree.y, width: tree.width, height: tree.height, color: tree.style.background.clone() }); } if let Some(text) = &tree.text { commands.push(PaintCommand::Text { x: tree.x, y: tree.y, value: text.clone(), color: tree.style.color.clone(), size: tree.style.font_size }); } for child in &tree.children { paint_tree(child, commands); } }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HttpResponse { pub status: u16, pub headers: HashMap<String, String>, pub body: String }
pub fn fetch_http(input: &str) -> Result<HttpResponse, String> {
    let url = Url::parse(input).map_err(|e| e.to_string())?;
    if url.scheme() != "http" { return Err("Bree transport currently supports http only".into()); }
    let host = url.host_str().ok_or("missing host")?;
    let port = url.port().unwrap_or(80);
    let path = if url.path().is_empty() { "/" } else { url.path() };
    use std::io::{Read, Write};
    use std::net::TcpStream;
    let mut stream = TcpStream::connect((host, port)).map_err(|e| e.to_string())?;
    stream.set_read_timeout(Some(std::time::Duration::from_secs(12))).map_err(|e| e.to_string())?;
    stream.set_write_timeout(Some(std::time::Duration::from_secs(12))).map_err(|e| e.to_string())?;
    let request = format!("GET {} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\nUser-Agent: Bree/0.1\r\n\r\n", path, host);
    stream.write_all(request.as_bytes()).map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    let mut chunk = [0u8; 8192];
    while bytes.len() < 8 * 1024 * 1024 { let count = stream.read(&mut chunk).map_err(|e| e.to_string())?; if count == 0 { break; } bytes.extend_from_slice(&chunk[..count]); }
    if bytes.len() >= 8 * 1024 * 1024 { return Err("response exceeds 8 MiB limit".into()); }
    parse_http_response(&bytes)
}

pub fn fetch_url(input: &str) -> Result<HttpResponse, String> {
    let mut current = Url::parse(input).map_err(|e| e.to_string())?;
    for _ in 0..5 {
        let response = match current.scheme() { "http" => fetch_http(current.as_str())?, "https" => fetch_https(&current)?, _ => return Err("Bree supports http and https URLs".into()) };
        if matches!(response.status, 301|302|303|307|308) { if let Some(location)=response.headers.get("location") { current=current.join(location).map_err(|e| e.to_string())?; continue; } }
        return Ok(response);
    }
    Err("too many redirects".into())
}

fn parse_http_response(bytes: &[u8]) -> Result<HttpResponse, String> {
    let marker = b"\r\n\r\n";
    let split = bytes.windows(marker.len()).position(|window| window == marker).ok_or("invalid HTTP response")?;
    let head = String::from_utf8_lossy(&bytes[..split]);
    let mut lines = head.lines();
    let status = lines.next().and_then(|line| line.split_whitespace().nth(1)).and_then(|value| value.parse().ok()).ok_or("invalid status")?;
    let headers: HashMap<String, String> = lines.filter_map(|line| line.split_once(':')).map(|(k,v)| (k.trim().to_ascii_lowercase(), v.trim().to_string())).collect();
    let raw_body = &bytes[split + marker.len()..];
    let body_bytes: Vec<u8> = if headers.get("transfer-encoding").map(|v| v.to_ascii_lowercase().contains("chunked")).unwrap_or(false) { decode_chunked(raw_body)? } else if let Some(length) = headers.get("content-length").and_then(|v| v.parse::<usize>().ok()) { raw_body[..length.min(raw_body.len())].to_vec() } else { raw_body.to_vec() };
    let decoded = decode_content(&body_bytes, headers.get("content-encoding").map(String::as_str))?;
    Ok(HttpResponse { status, headers, body: String::from_utf8_lossy(&decoded).to_string() })
}
fn decode_content(body: &[u8], encoding: Option<&str>) -> Result<Vec<u8>, String> { let Some(value)=encoding else { return Ok(body.to_vec()) }; use std::io::Read; let mut output=Vec::new(); match value.to_ascii_lowercase().as_str() { "gzip" => { let mut decoder=flate2::read::GzDecoder::new(body); decoder.take(8*1024*1024+1).read_to_end(&mut output).map_err(|e|e.to_string())?; }, "deflate" => { let mut decoder=flate2::read::ZlibDecoder::new(body); decoder.take(8*1024*1024+1).read_to_end(&mut output).map_err(|e|e.to_string())?; }, "identity" => return Ok(body.to_vec()), _ => return Err(format!("unsupported content encoding: {}",value)) } if output.len()>8*1024*1024 { return Err("decoded response exceeds 8 MiB limit".into()); } Ok(output) }
fn decode_chunked(raw: &[u8]) -> Result<Vec<u8>, String> { let mut output=Vec::new(); let mut cursor=0; loop { let end=raw[cursor..].windows(2).position(|w| w==b"\r\n").ok_or("invalid chunk header")?+cursor; let size_text=String::from_utf8_lossy(&raw[cursor..end]); let size=usize::from_str_radix(size_text.split(';').next().unwrap_or("0").trim(),16).map_err(|_|"invalid chunk size")?; cursor=end+2; if size==0 { break; } if cursor+size>raw.len() { return Err("truncated chunk".into()); } output.extend_from_slice(&raw[cursor..cursor+size]); cursor+=size; if raw.get(cursor..cursor+2)!=Some(b"\r\n") { return Err("invalid chunk terminator".into()); } cursor+=2; if output.len()>8*1024*1024 { return Err("response exceeds 8 MiB limit".into()); } } Ok(output) }

fn fetch_https(url: &Url) -> Result<HttpResponse, String> {
    use rustls::{ClientConfig, ClientConnection, RootCertStore, StreamOwned};
    use std::io::{Read, Write};
    use std::net::TcpStream;
    use std::sync::Arc;
    let host = url.host_str().ok_or("missing host")?;
    let port = url.port().unwrap_or(443);
    let root_store = RootCertStore { roots: webpki_roots::TLS_SERVER_ROOTS.to_vec() };
    let config = ClientConfig::builder().with_root_certificates(root_store).with_no_client_auth();
    let server_name = rustls::pki_types::ServerName::try_from(host.to_string()).map_err(|e| e.to_string())?;
    let connection = ClientConnection::new(Arc::new(config), server_name).map_err(|e| e.to_string())?;
    let stream = TcpStream::connect((host, port)).map_err(|e| e.to_string())?;
    stream.set_read_timeout(Some(std::time::Duration::from_secs(12))).map_err(|e| e.to_string())?;
    stream.set_write_timeout(Some(std::time::Duration::from_secs(12))).map_err(|e| e.to_string())?;
    let mut tls = StreamOwned::new(connection, stream);
    let path = if url.path().is_empty() { "/" } else { url.path() };
    let request = format!("GET {} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\nUser-Agent: Bree/0.1\r\n\r\n", path, host);
    tls.write_all(request.as_bytes()).map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    let mut chunk = [0u8; 8192];
    while bytes.len() < 8 * 1024 * 1024 { let count = tls.read(&mut chunk).map_err(|e| e.to_string())?; if count == 0 { break; } bytes.extend_from_slice(&chunk[..count]); }
    if bytes.len() >= 8 * 1024 * 1024 { return Err("response exceeds 8 MiB limit".into()); }
    parse_http_response(&bytes)
}

pub fn resolve_url(base: &str, target: &str) -> Result<String, String> { let base_url = Url::parse(base).map_err(|e| e.to_string())?; if let Ok(absolute) = Url::parse(target) { return Ok(absolute.to_string()); } base_url.join(target).map(|url| url.to_string()).map_err(|e| e.to_string()) }
pub fn link_at(node: &Node, box_node: &LayoutBox, x: i32, y: i32, scroll: i32) -> Option<String> { let local_y = y + scroll - 82; if x < box_node.x || x >= box_node.x + box_node.width as i32 || local_y < box_node.y || local_y >= box_node.y + box_node.height as i32 { return None; } match node { Node::Element(element) => { if let Some(href) = element.attrs.get("href") { return Some(href.clone()); } let mut index = 0; for child in &element.children { if let Some(child_box) = box_node.children.get(index) { if let Some(found) = link_at(child, child_box, x, y, scroll) { return Some(found); } index += 1; } } None }, Node::Text(_) => None } }

#[cfg(test)]
mod tests { use super::*; #[test] fn parses_dom_tree() { let tree = parse_html("<main id='app'><h1>Hello</h1><p class='copy'>World</p></main>"); if let Node::Element(root) = tree { assert_eq!(root.children.len(), 1); } else { panic!() } } #[test] fn recovers_malformed_nesting() { let tree = parse_html("<main><p>one<div>two</main>"); let page = layout(&tree, &[], 800); assert!(page.height > 0); } #[test] fn applies_css_and_layout() { let tree = parse_html("<main><p>Hello</p></main>"); let rules = parse_css("p { color: #ff0000; padding: 4px; }"); let page = layout(&tree, &rules, 800); assert!(page.height > 0); } #[test] fn parses_chunked_response() { let raw=b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nHello\r\n6\r\n World\r\n0\r\n\r\n"; let response=parse_http_response(raw).unwrap(); assert_eq!(response.body,"Hello World"); } #[test] fn applies_authored_styles() { let tree=parse_html("<style>p, .note { color: #ff0000; }</style><p class='note' style='padding: 7px'>Hello</p>"); let mut css=String::new(); collect_styles(&tree,&mut css); let rules=parse_css(&css); if let Node::Element(root)=&tree { if let Node::Element(element)=&root.children[1] { let style=style_for(element,&rules); assert_eq!(style.color,Color(255,0,0,255)); assert_eq!(style.padding,7); } } } #[test] fn decodes_gzip_response() { use flate2::{Compression,write::GzEncoder}; use std::io::Write; let mut encoder=GzEncoder::new(Vec::new(),Compression::fast()); encoder.write_all(b"<main>compressed</main>").unwrap(); let compressed=encoder.finish().unwrap(); let decoded=decode_content(&compressed,Some("gzip")).unwrap(); assert_eq!(decoded,b"<main>compressed</main>"); } #[test] fn decodes_entities_and_unicode() { let tree=parse_html("<p>A &amp; B &lt; C 中文</p>"); if let Node::Element(root)=tree { if let Node::Element(p)=&root.children[0] { if let Node::Text(text)=&p.children[0] { assert_eq!(text,"A & B < C 中文"); assert_eq!(text.chars().count(),12); } } } } #[test] fn preserves_http_error_status() { let raw=b"HTTP/1.1 404 Not Found\r\nContent-Length: 9\r\n\r\nnot found"; let response=parse_http_response(raw).unwrap(); assert_eq!(response.status,404); assert_eq!(response.body,"not found"); } #[test] fn routes_secure_urls() { assert!(fetch_url("ftp://example.com").is_err()); assert!(Url::parse("https://example.com").is_ok()); } }