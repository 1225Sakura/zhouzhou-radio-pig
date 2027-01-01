//! 从我们自己的 v1.0.4 使用/server/lib/blindbox.mjs 重写：模糊匹配、候选池、随机抽取。
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Song {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub tags: Vec<String>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct DrawSuccess {
    pub song: Song,
    pub roll: Vec<String>,
}

fn norm(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .to_lowercase()
}
fn strip(s: &str) -> String {
    s.trim().to_string()
}

fn fuzzy(a: &str, b: &str) -> bool {
    if a.is_empty() || b.is_empty() {
        return false;
    }
    if a.contains(b) || b.contains(a) {
        return true;
    }
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    if (a.len() as isize - b.len() as isize).abs() > 1 {
        return false;
    }
    let (mut i, mut j, mut diffs) = (0usize, 0usize, 0i32);
    while i < a.len() && j < b.len() {
        if a[i] == b[j] {
            i += 1;
            j += 1;
            continue;
        }
        diffs += 1;
        if diffs > 1 {
            return false;
        }
        if a.len() > b.len() {
            i += 1;
        } else if a.len() < b.len() {
            j += 1;
        } else {
            i += 1;
            j += 1;
        }
    }
    true
}
fn matches_tag(tags: &[String], tag: &str) -> bool {
    let t = norm(tag);
    tags.iter().any(|x| fuzzy(&norm(x), &t))
}
/// 与旧版 candidates() 相同的筛选；drawn 是已经抽过的 songId。
pub fn candidates<'a>(songs: &'a [Song], tag: &str, drawn: &[String]) -> Vec<&'a Song> {
    songs
        .iter()
        .filter(|s| !drawn.iter().any(|d| d == &s.id) && matches_tag(&s.tags, tag))
        .collect()
}
/// 与旧版 draw() 相同：先找匹配，再从排除 drawn 的候选池抽一首，生成两个诱饵 + 真结果。
pub fn draw<F: FnMut(usize) -> usize>(
    songs: &[Song],
    tag: &str,
    drawn: &[String],
    mut rng: F,
) -> Result<DrawSuccess, &'static str> {
    let matched: Vec<&Song> = songs.iter().filter(|s| matches_tag(&s.tags, tag)).collect();
    if matched.is_empty() {
        return Err("no-match");
    }
    let pool: Vec<&Song> = matched
        .into_iter()
        .filter(|s| !drawn.iter().any(|d| d == &s.id))
        .collect();
    if pool.is_empty() {
        return Err("exhausted");
    }
    let idx = rng(pool.len());
    let song = pool[idx].clone();
    let mut decoys: Vec<&Song> = pool
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != idx)
        .map(|(_, s)| *s)
        .collect();
    let mut roll: Vec<String> = Vec::new();
    while roll.len() < 2 && !decoys.is_empty() {
        let k = rng(decoys.len());
        roll.push(decoys.remove(k).title.clone());
    }
    if roll.len() == 2 && rng(2) != 0 {
        roll.reverse();
    }
    roll.push(song.title.clone());
    Ok(DrawSuccess { song, roll })
}

/// Q-10：每行“歌名 | 标签1, 标签2”。空行跳过；无标签也可。
pub fn parse_bulk(text: &str, start_id: usize) -> Vec<Song> {
    let mut out = Vec::new();
    for line in text.split('\n') {
        let l = line.trim_end_matches('\r').trim();
        if l.is_empty() {
            continue;
        }
        let mut parts = l.splitn(2, '|');
        let title = strip(parts.next().unwrap_or(""));
        if title.is_empty() {
            continue;
        }
        let tags: Vec<String> = parts
            .next()
            .unwrap_or("")
            .split([',', '，', '、'])
            .map(strip)
            .filter(|s| !s.is_empty())
            .collect();
        out.push(Song {
            id: format!("s_{}", start_id + out.len()),
            title,
            tags,
        });
    }
    out
}
