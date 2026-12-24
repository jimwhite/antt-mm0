use crate::error::{Error, Result};
use crate::export::{
    checked_identity, ExportFile, Identity, Reader, MAX_EXPORT_BYTES, MAX_MESSAGE_BYTES,
};

pub const REQUEST_MAGIC: &[u8; 16] = b"ANTT-MM0-REQUEST";
pub const REQUEST_VERSION: u32 = 1;
pub const PROFILE_E1: u8 = 1;
pub const POLICY_STRICT: u8 = 0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub root_name: String,
    pub item_number: u32,
    pub export: Vec<u8>,
    pub interface_message: Vec<u8>,
    pub body_message: Vec<u8>,
}

impl Request {
    pub fn from_identity(
        export: Vec<u8>,
        file: &ExportFile,
        root_name: &str,
        item_number: u32,
    ) -> Result<Self> {
        let identity = checked_identity(file, root_name, item_number)?;
        Ok(Self::for_identity(export, identity))
    }

    pub fn for_identity(export: Vec<u8>, identity: Identity) -> Self {
        Self {
            root_name: identity.root_name,
            item_number: identity.item_number,
            export,
            interface_message: identity.interface_message,
            body_message: identity.body_message,
        }
    }

    pub fn validate(&self) -> Result<Identity> {
        let file = ExportFile::parse(&self.export)?;
        let identity = checked_identity(&file, &self.root_name, self.item_number)?;
        if self.interface_message != identity.interface_message {
            return Err(Error::invalid(
                "requested interface/type message differs from the selected export item",
            ));
        }
        if self.body_message != identity.body_message {
            return Err(Error::invalid(
                "requested body message differs from the selected export item",
            ));
        }
        Ok(identity)
    }

    pub fn encode(&self) -> Result<Vec<u8>> {
        let capacity = 32usize
            .checked_add(self.export.len())
            .and_then(|n| n.checked_add(self.interface_message.len()))
            .and_then(|n| n.checked_add(self.body_message.len()))
            .and_then(|n| n.checked_add(self.root_name.len()))
            .and_then(|n| n.checked_add(64))
            .ok_or_else(|| Error::resource("request size overflow"))?;
        let mut out = Vec::with_capacity(capacity);
        out.extend_from_slice(REQUEST_MAGIC);
        put_u32(&mut out, REQUEST_VERSION);
        out.push(PROFILE_E1);
        out.push(POLICY_STRICT);
        put_u32(&mut out, self.item_number);
        put_bytes(&mut out, self.root_name.as_bytes())?;
        put_bytes(&mut out, &self.export)?;
        put_bytes(&mut out, &self.interface_message)?;
        put_bytes(&mut out, &self.body_message)?;
        Ok(out)
    }

    pub fn parse(bytes: &[u8]) -> Result<Self> {
        let mut r = Reader::new(bytes);
        if r.take(16)? != REQUEST_MAGIC {
            return Err(Error::malformed("wrong request magic"));
        }
        let version = r.u32()?;
        if version != REQUEST_VERSION {
            return Err(Error::unsupported(format!(
                "request version {version} is unsupported"
            )));
        }
        let profile = r.u8()?;
        if profile != PROFILE_E1 {
            return Err(Error::unsupported(format!(
                "request profile {profile} is outside E1"
            )));
        }
        let policy = r.u8()?;
        if policy != POLICY_STRICT {
            return Err(Error::unsupported(format!(
                "request policy {policy} is not strict"
            )));
        }
        let item_number = r.u32()?;
        let root_name = r.string()?;
        let export = r.bytes(MAX_EXPORT_BYTES)?.to_vec();
        let interface_message = r.bytes(MAX_MESSAGE_BYTES)?.to_vec();
        let body_message = r.bytes(MAX_MESSAGE_BYTES)?.to_vec();
        r.finish("request")?;
        Ok(Self {
            root_name,
            item_number,
            export,
            interface_message,
            body_message,
        })
    }
}

fn put_u32(out: &mut Vec<u8>, n: u32) {
    out.extend_from_slice(&n.to_le_bytes());
}

fn put_bytes(out: &mut Vec<u8>, bytes: &[u8]) -> Result<()> {
    let n = u64::try_from(bytes.len()).map_err(|_| Error::resource("length does not fit u64"))?;
    out.extend_from_slice(&n.to_le_bytes());
    out.extend_from_slice(bytes);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_round_trip() {
        let request = Request {
            root_name: "id".into(),
            item_number: 7,
            export: vec![1, 2, 3],
            interface_message: vec![4],
            body_message: vec![5, 6],
        };
        let encoded = request.encode().unwrap();
        assert_eq!(&encoded[16..26], &[1, 0, 0, 0, 1, 0, 7, 0, 0, 0]);
        assert_eq!(Request::parse(&encoded).unwrap(), request);
    }
}
