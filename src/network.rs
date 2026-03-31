use anyhow::Result;

pub fn extract_head_hash(body: &[u8]) -> Result<String> {
    let mut first_flush = false;
    let mut i = 0;
    let mut pkt_lines = Vec::new();

    while i < body.len() {
        if !first_flush {
            if &body[i..i + 4] == b"0000" {
                i += 4;
                first_flush = true;
                continue;
            } else {
                i += 1;
                continue;
            }
        }

        if &body[i..i + 4] == b"0000" {
            break;
        }

        let len = u32::from_str_radix(
            std::str::from_utf8(&body[i..i + 4])?,
            16,
        )? as usize - 4;

        i += 4;

        pkt_lines.push(std::str::from_utf8(&body[i..i + len])?.to_string());
        i += len;
    }

    let hash = pkt_lines[1]
        .split_whitespace()
        .next()
        .unwrap()
        .to_string();

    Ok(hash)
}

pub fn fetch_pack(url: &str, hash: &str) -> Result<Vec<u8>> {
    let client = reqwest::blocking::Client::new();

    let body = format!("0032want {}\n00000009done\n", hash);

    let pack = client
        .post(format!("{}/git-upload-pack", url))
        .body(body)
        .header("Content-Type", "application/x-git-upload-pack-request")
        .send()?
        .bytes()?;

    Ok(pack.to_vec())
}