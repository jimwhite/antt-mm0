use crate::error::{Error, Result};
use crate::sha256;
use std::collections::BTreeSet;

pub const MAX_EXPORT_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_MESSAGE_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_ITEMS: usize = 4096;
pub const MAX_TERM_NODES: usize = 1_000_000;
pub const HEADER: &str = "antt stored items 2";

#[derive(Clone)]
pub struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, at: 0 }
    }
    pub fn position(&self) -> usize {
        self.at
    }
    pub fn remaining(&self) -> usize {
        self.bytes.len() - self.at
    }
    pub fn is_empty(&self) -> bool {
        self.at == self.bytes.len()
    }

    pub fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let end = self
            .at
            .checked_add(n)
            .ok_or_else(|| Error::resource("byte offset overflow"))?;
        if end > self.bytes.len() {
            return Err(Error::malformed(format!(
                "truncated input at byte {}: need {n} bytes",
                self.at
            )));
        }
        let out = &self.bytes[self.at..end];
        self.at = end;
        Ok(out)
    }

    pub fn u8(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }

    pub fn u32(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(
            self.take(4)?.try_into().expect("four bytes"),
        ))
    }

    pub fn u64(&mut self) -> Result<u64> {
        Ok(u64::from_le_bytes(
            self.take(8)?.try_into().expect("eight bytes"),
        ))
    }

    pub fn count(&mut self, limit: usize) -> Result<usize> {
        let n = self.u32()? as usize;
        if n > limit || n > self.remaining() {
            return Err(Error::resource(format!(
                "count {n} exceeds input bounds at byte {}",
                self.at - 4
            )));
        }
        Ok(n)
    }

    pub fn bytes(&mut self, limit: usize) -> Result<&'a [u8]> {
        let n = self.u64()?;
        let n = usize::try_from(n).map_err(|_| Error::resource("length does not fit this host"))?;
        if n > limit {
            return Err(Error::resource(format!(
                "byte field of {n} bytes exceeds limit {limit}"
            )));
        }
        self.take(n)
    }

    pub fn string(&mut self) -> Result<String> {
        let bytes = self.bytes(1024 * 1024)?;
        let text = std::str::from_utf8(bytes).map_err(|_| {
            Error::malformed(format!("invalid UTF-8 at byte {}", self.at - bytes.len()))
        })?;
        Ok(text.to_owned())
    }

    pub fn expect_u8(&mut self, expected: u8) -> Result<()> {
        let actual = self.u8()?;
        if actual != expected {
            return Err(Error::malformed(format!(
                "expected byte {expected}, found {actual} at byte {}",
                self.at - 1
            )));
        }
        Ok(())
    }

    pub fn finish(self, what: &str) -> Result<()> {
        if self.is_empty() {
            Ok(())
        } else {
            Err(Error::malformed(format!(
                "{} trailing bytes after {what}",
                self.remaining()
            )))
        }
    }
}

#[derive(Debug, Clone)]
pub struct Item {
    pub kind: u8,
    pub name: String,
    pub number: u32,
    pub admission: u8,
    pub digests: Vec<[u8; 32]>,
    pub messages: Vec<Vec<u8>>,
    pub beside: Vec<u8>,
    pub level_names: Vec<String>,
    pub mentions: Vec<u32>,
}

impl Item {
    pub fn recompute_digest(&mut self, message_index: usize) -> Result<()> {
        let message = self
            .messages
            .get(message_index)
            .ok_or_else(|| Error::invalid("message index out of range"))?;
        self.digests[message_index] = sha256::digest(message);
        Ok(())
    }

    pub fn encode_definition_beside(&mut self) -> Result<()> {
        if self.kind != 1 {
            return Err(Error::unsupported(
                "only definition beside fields can be rebuilt in E1",
            ));
        }
        let mut out = Vec::new();
        out.extend_from_slice(
            &u32::try_from(self.level_names.len())
                .map_err(|_| Error::resource("too many level names"))?
                .to_le_bytes(),
        );
        for name in &self.level_names {
            out.extend_from_slice(
                &u64::try_from(name.len())
                    .map_err(|_| Error::resource("level name too long"))?
                    .to_le_bytes(),
            );
            out.extend_from_slice(name.as_bytes());
        }
        out.extend_from_slice(
            &u32::try_from(self.mentions.len())
                .map_err(|_| Error::resource("too many mentions"))?
                .to_le_bytes(),
        );
        for mention in &self.mentions {
            out.extend_from_slice(&mention.to_le_bytes());
        }
        self.beside = out;
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct ExportFile {
    pub build: String,
    pub made_by: String,
    pub clean: bool,
    pub items: Vec<Item>,
}

impl ExportFile {
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > MAX_EXPORT_BYTES {
            return Err(Error::resource("export exceeds 16 MiB E1 limit"));
        }
        let mut r = Reader::new(bytes);
        let header = r.string()?;
        if header != HEADER {
            return Err(Error::unsupported(format!(
                "unsupported export header {header:?}; whole-session '{HEADER}' is required"
            )));
        }
        let build = r.string()?;
        let made_by = r.string()?;
        let clean = match r.u8()? {
            0 => false,
            1 => true,
            other => return Err(Error::malformed(format!("invalid trust byte {other}"))),
        };
        let count = r.count(MAX_ITEMS)?;
        let mut items = Vec::with_capacity(count);
        let mut names = BTreeSet::new();
        for index in 0..count {
            let kind = r.u8()?;
            let digest_count = match kind {
                1 => 2,
                2 | 3 => 1,
                other => {
                    return Err(Error::unsupported(format!(
                        "item {index} has unknown kind {other}"
                    )))
                }
            };
            let name = r.string()?;
            if name.is_empty() || !names.insert(name.clone()) {
                return Err(Error::malformed(format!(
                    "empty or duplicate item name {name:?}"
                )));
            }
            let number = r.u32()?;
            if number as usize != index {
                return Err(Error::malformed(format!(
                    "item {name:?} has number {number}, expected {index}"
                )));
            }
            let admission = r.u8()?;
            if !(1..=3).contains(&admission) {
                return Err(Error::unsupported(format!(
                    "item {name:?} has admission {admission}; parts/named items are outside E1"
                )));
            }
            let mut digests = Vec::with_capacity(digest_count);
            let mut messages = Vec::with_capacity(digest_count);
            for message_index in 0..digest_count {
                let digest: [u8; 32] = r.take(32)?.try_into().expect("32 bytes");
                let message = r.bytes(MAX_MESSAGE_BYTES)?.to_vec();
                let actual = sha256::digest(&message);
                if actual != digest {
                    return Err(Error::malformed(format!(
                        "item {name:?} message {message_index} digest mismatch: recorded {}, actual {}",
                        sha256::hex(&digest), sha256::hex(&actual)
                    )));
                }
                digests.push(digest);
                messages.push(message);
            }
            let beside = r.bytes(MAX_MESSAGE_BYTES)?;
            let mut b = Reader::new(beside);
            let level_count = b.count(256)?;
            let mut level_names = Vec::with_capacity(level_count);
            for _ in 0..level_count {
                level_names.push(b.string()?);
            }
            let mention_count = b.count(count)?;
            let mut mentions = Vec::with_capacity(mention_count);
            let mut seen = BTreeSet::new();
            for _ in 0..mention_count {
                let mention = b.u32()?;
                if mention as usize >= index {
                    return Err(Error::malformed(format!(
                        "item {name:?} mentions non-earlier item {mention}"
                    )));
                }
                if !seen.insert(mention) {
                    return Err(Error::malformed(format!(
                        "item {name:?} repeats mention {mention}"
                    )));
                }
                mentions.push(mention);
            }
            if kind == 1 {
                b.finish("definition beside fields")?;
            }
            if kind == 1 && admission == 2 && messages[1] != b"antt def assumed" {
                return Err(Error::malformed(format!(
                    "assumed definition {name:?} does not have the required assumed-body message"
                )));
            }
            items.push(Item {
                kind,
                name,
                number,
                admission,
                digests,
                messages,
                beside: beside.to_vec(),
                level_names,
                mentions,
            });
        }
        r.finish("export")?;
        Ok(Self {
            build,
            made_by,
            clean,
            items,
        })
    }

    pub fn encode(&self) -> Result<Vec<u8>> {
        fn u32le(out: &mut Vec<u8>, n: u32) {
            out.extend_from_slice(&n.to_le_bytes());
        }
        fn u64le(out: &mut Vec<u8>, n: u64) {
            out.extend_from_slice(&n.to_le_bytes());
        }
        fn bytes(out: &mut Vec<u8>, value: &[u8]) -> Result<()> {
            u64le(
                out,
                u64::try_from(value.len())
                    .map_err(|_| Error::resource("length does not fit u64"))?,
            );
            out.extend_from_slice(value);
            Ok(())
        }
        let mut out = Vec::new();
        bytes(&mut out, HEADER.as_bytes())?;
        bytes(&mut out, self.build.as_bytes())?;
        bytes(&mut out, self.made_by.as_bytes())?;
        out.push(u8::from(self.clean));
        u32le(
            &mut out,
            u32::try_from(self.items.len()).map_err(|_| Error::resource("too many items"))?,
        );
        for item in &self.items {
            out.push(item.kind);
            bytes(&mut out, item.name.as_bytes())?;
            u32le(&mut out, item.number);
            out.push(item.admission);
            if item.digests.len() != item.messages.len() {
                return Err(Error::invalid("digest/message count mismatch"));
            }
            for (digest, message) in item.digests.iter().zip(&item.messages) {
                out.extend_from_slice(digest);
                bytes(&mut out, message)?;
            }
            bytes(&mut out, &item.beside)?;
        }
        Ok(out)
    }

    pub fn item(&self, name: &str) -> Result<&Item> {
        self.items
            .iter()
            .find(|item| item.name == name)
            .ok_or_else(|| {
                Error::missing(format!("requested root {name:?} is absent from the export"))
            })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Level {
    pub constant: u64,
    pub summands: Vec<(u32, u64)>,
}

impl Level {
    fn read(r: &mut Reader<'_>) -> Result<Self> {
        let constant = r.u64()?;
        let count = r.count(256)?;
        let mut summands = Vec::with_capacity(count);
        let mut previous = None;
        for _ in 0..count {
            let parameter = r.u32()?;
            let offset = r.u64()?;
            if previous.is_some_and(|p| parameter <= p) || offset > constant {
                return Err(Error::malformed("non-canonical level normal form"));
            }
            previous = Some(parameter);
            summands.push((parameter, offset));
        }
        Ok(Self { constant, summands })
    }

    pub fn is_zero(&self) -> bool {
        self.constant == 0 && self.summands.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Node {
    Var(u32),
    Type(Level),
    Pi(usize, usize),
    Lam(usize),
}

impl Node {
    fn arity(&self) -> usize {
        match self {
            Node::Pi(_, _) => 2,
            Node::Lam(_) => 1,
            _ => 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawRoot {
    pub nodes: Vec<Node>,
    pub root: usize,
}

impl RawRoot {
    fn read(r: &mut Reader<'_>) -> Result<Self> {
        enum Task {
            Node(Option<usize>),
            Close(usize),
        }
        let mut tasks = vec![Task::Node(None)];
        let mut nodes: Vec<Node> = Vec::new();
        let mut children: Vec<Vec<usize>> = Vec::new();
        let mut complete = Vec::new();
        let mut root = None;
        while let Some(task) = tasks.pop() {
            match task {
                Task::Close(id) => {
                    if children[id].len() != nodes[id].arity() {
                        return Err(Error::malformed("internal term arity mismatch"));
                    }
                    complete[id] = true;
                }
                Task::Node(parent) => {
                    let at = r.position();
                    let tag = r.u8()?;
                    if tag == 0 {
                        let ordinal = r.u32()? as usize;
                        let Some(&target) = complete.get(ordinal) else {
                            return Err(Error::malformed(format!("back-reference ordinal {ordinal} has no first occurrence at byte {at}")));
                        };
                        if !target {
                            return Err(Error::malformed(format!(
                                "back-reference to incomplete node {ordinal} at byte {at}"
                            )));
                        }
                        let Some(parent) = parent else {
                            return Err(Error::malformed("a root cannot be a back-reference"));
                        };
                        children[parent].push(ordinal);
                        continue;
                    }
                    let id = nodes.len();
                    if id >= MAX_TERM_NODES {
                        return Err(Error::resource("term node limit exceeded"));
                    }
                    let node = match tag {
                        1 => Node::Var(r.u32()?),
                        5 => Node::Type(Level::read(r)?),
                        6 => Node::Pi(usize::MAX, usize::MAX),
                        7 => Node::Lam(usize::MAX),
                        2 | 3 | 4 | 8..=54 => {
                            return Err(Error::unsupported(format!(
                                "term tag {tag} at byte {at} is outside the E1 profile"
                            )));
                        }
                        other => {
                            return Err(Error::malformed(format!(
                                "unknown term tag {other} at byte {at}"
                            )))
                        }
                    };
                    if let Some(parent) = parent {
                        children[parent].push(id);
                    } else if root.replace(id).is_some() {
                        return Err(Error::malformed("multiple term roots"));
                    }
                    let arity = node.arity();
                    nodes.push(node);
                    children.push(Vec::with_capacity(arity));
                    complete.push(false);
                    tasks.push(Task::Close(id));
                    for _ in 0..arity {
                        tasks.push(Task::Node(Some(id)));
                    }
                }
            }
        }
        let root = root.ok_or_else(|| Error::malformed("empty term stream"))?;
        // Replace arity placeholders with the actual child IDs after the iterative walk.
        for id in 0..nodes.len() {
            nodes[id] = match nodes[id] {
                Node::Pi(_, _) => Node::Pi(children[id][0], children[id][1]),
                Node::Lam(_) => Node::Lam(children[id][0]),
                ref leaf => leaf.clone(),
            };
        }
        r.expect_u8(255)?;
        Ok(Self { nodes, root })
    }

    pub fn is_identity_type(&self) -> bool {
        let Node::Pi(universe, function) = self.nodes[self.root] else {
            return false;
        };
        let Node::Type(level) = &self.nodes[universe] else {
            return false;
        };
        if !level.is_zero() {
            return false;
        }
        let Node::Pi(domain, codomain) = self.nodes[function] else {
            return false;
        };
        self.nodes[domain] == Node::Var(0) && self.nodes[codomain] == Node::Var(1)
    }

    pub fn is_identity_body(&self) -> bool {
        let Node::Lam(inner) = self.nodes[self.root] else {
            return false;
        };
        let Node::Lam(variable) = self.nodes[inner] else {
            return false;
        };
        self.nodes[variable] == Node::Var(0)
    }
}

#[derive(Debug, Clone)]
pub struct Identity {
    pub item_number: u32,
    pub root_name: String,
    pub interface_message: Vec<u8>,
    pub body_message: Vec<u8>,
    pub raw_type: RawRoot,
    pub raw_body: RawRoot,
}

pub fn checked_identity(
    file: &ExportFile,
    root_name: &str,
    expected_item: u32,
) -> Result<Identity> {
    if !file.clean {
        return Err(Error::unsupported(
            "E1 strict policy requires a clean whole-session trust byte",
        ));
    }
    let item = file.item(root_name)?;
    if item.number != expected_item {
        return Err(Error::invalid(format!(
            "request names item {expected_item}, but {root_name:?} is item {}",
            item.number
        )));
    }
    if item.kind != 1 {
        return Err(Error::unsupported("E1 root is not a definition"));
    }
    if item.admission != 1 {
        return Err(Error::unsupported(format!(
            "E1 strict policy refuses admission {} for {root_name:?}",
            item.admission
        )));
    }
    if !item.level_names.is_empty() {
        return Err(Error::unsupported(
            "E1 identity must have no level parameters (the upstream golden id is polymorphic)",
        ));
    }
    if !item.mentions.is_empty() {
        return Err(Error::missing(
            "E1 identity has unresolved declaration dependencies in the selected closure",
        ));
    }
    if item.number as usize + 1 != file.items.len() {
        return Err(Error::unsupported(
            "E1 formal profile requires the selected root to be the last item",
        ));
    }
    if file.items.iter().any(|entry| entry.kind != 1) {
        return Err(Error::unsupported(
            "E1 formal profile requires an all-definition export",
        ));
    }
    let mut iface = Reader::new(&item.messages[0]);
    if iface.string()? != "antt def iface" {
        return Err(Error::malformed("wrong definition interface message tag"));
    }
    let level_arity = iface.u32()?;
    if level_arity != 0 {
        return Err(Error::unsupported(
            "E1 supports only the monomorphic identity",
        ));
    }
    let raw_type = RawRoot::read(&mut iface)?;
    iface.finish("interface message")?;
    let mut body = Reader::new(&item.messages[1]);
    if body.string()? != "antt def body" {
        return Err(Error::malformed("wrong definition body message tag"));
    }
    let raw_body = RawRoot::read(&mut body)?;
    body.finish("body message")?;
    if !raw_type.is_identity_type() {
        return Err(Error::invalid(
            "selected type is not exactly Pi(Type 0, Pi(Var 0, Var 1))",
        ));
    }
    if !raw_body.is_identity_body() {
        return Err(Error::invalid(
            "selected body is not exactly Lam(Lam(Var 0)); typing/body binding failed",
        ));
    }
    Ok(Identity {
        item_number: item.number,
        root_name: root_name.to_owned(),
        interface_message: item.messages[0].clone(),
        body_message: item.messages[1].clone(),
        raw_type,
        raw_body,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stream(bytes: &[u8]) -> RawRoot {
        let mut r = Reader::new(bytes);
        let root = RawRoot::read(&mut r).unwrap();
        r.finish("test root").unwrap();
        root
    }

    #[test]
    fn decodes_identity_roots() {
        let ty = stream(&[
            6, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 6, 1, 0, 0, 0, 0, 1, 1, 0, 0, 0, 255,
        ]);
        let body = stream(&[7, 7, 1, 0, 0, 0, 0, 255]);
        assert!(ty.is_identity_type());
        assert!(body.is_identity_body());
    }

    #[test]
    fn rejects_incomplete_back_reference() {
        let mut r = Reader::new(&[6, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 255]);
        assert!(RawRoot::read(&mut r).is_err());
    }

    #[test]
    fn completed_dag_back_reference_is_accepted() {
        // Pi(Type 0, <back-ref to the completed Type 0, whose ordinal is 1>).
        let root = stream(&[6, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 255]);
        assert_eq!(root.nodes.len(), 2);
    }
}
