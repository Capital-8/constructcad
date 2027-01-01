//! BCF (BIM Collaboration Format) 2.1 files: issues about a model that
//! coordination programs exchange, each a topic with a status, a
//! description, comments and a viewpoint (a camera and the elements it is
//! about, by IFC GlobalId). [`write`] makes a `.bcf` (a ZIP archive with a
//! folder per topic) and [`read`] takes one apart; neither knows about the
//! project (see `commands::clash`).

use glam::DVec3;
use std::fmt::Write as _;

/// The largest `.bcf` file read (bytes).
pub const MAX_FILE: u64 = 256 << 20;
/// The largest entry of one read (bytes, unpacked).
const MAX_ENTRY: u64 = 32 << 20;
/// The most topics read from one file.
pub const MAX_TOPICS: usize = 10_000;
/// The most components one viewpoint keeps.
const MAX_COMPONENTS: usize = 10_000;

/// A camera looking at a topic (meters, IFC world coordinates).
#[derive(Debug, Clone, PartialEq)]
pub struct Camera {
    pub position: DVec3,
    pub direction: DVec3,
    pub up: DVec3,
    /// Field of view in degrees (perspective).
    pub field_of_view: f64,
}

impl Camera {
    /// A camera looking down at `target` from the south-east at `distance`.
    pub fn looking_at(target: DVec3, distance: f64) -> Self {
        let direction = DVec3::new(-1.0, 1.0, -0.8).normalize();
        let right = direction.cross(DVec3::Z).normalize();
        Self { position: target - direction * distance, direction, up: right.cross(direction), field_of_view: 60.0 }
    }
}

/// A comment of a topic.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Comment {
    pub date: String,
    pub author: String,
    pub text: String,
}

/// An issue.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Topic {
    /// Its GUID (`xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx`).
    pub guid: String,
    pub title: String,
    /// `Open`, `In Progress`, `Closed`… (free text in BCF).
    pub status: String,
    /// `Clash`, `Issue`, `Request`… (free text in BCF).
    pub topic_type: String,
    pub description: String,
    pub author: String,
    /// ISO 8601 date and time.
    pub date: String,
    pub comments: Vec<Comment>,
    /// The IFC GlobalIds of the elements it is about.
    pub components: Vec<String>,
    pub camera: Option<Camera>,
}

/// A 128-bit id written as a GUID.
pub fn guid_text(n: u128) -> String {
    let h = format!("{n:032x}");
    format!("{}-{}-{}-{}-{}", &h[0..8], &h[8..12], &h[12..16], &h[16..20], &h[20..32])
}

fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            // Control characters other than tab and line breaks are not XML.
            c if (c as u32) < 0x20 && !matches!(c, '\t' | '\n' | '\r') => {}
            c => out.push(c),
        }
    }
    out
}

fn point(tag: &str, p: DVec3) -> String {
    format!("<{tag}><X>{}</X><Y>{}</Y><Z>{}</Z></{tag}>", p.x, p.y, p.z)
}

/// A viewpoint's GUID, made from its topic's.
fn viewpoint_guid(topic: &str) -> String {
    let hex: String = topic.chars().filter(char::is_ascii_hexdigit).collect();
    let n = u128::from_str_radix(&hex, 16).unwrap_or(0) ^ 0x5bcf_0000_0000_0000_0000_0000_0000_0001;
    guid_text(n)
}

fn markup(t: &Topic) -> String {
    let mut x = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<Markup>\n");
    let _ = writeln!(
        x,
        "  <Topic Guid=\"{}\" TopicType=\"{}\" TopicStatus=\"{}\">",
        esc(&t.guid),
        esc(&t.topic_type),
        esc(&t.status)
    );
    let _ = writeln!(x, "    <Title>{}</Title>", esc(&t.title));
    let _ = writeln!(x, "    <CreationDate>{}</CreationDate>", esc(&t.date));
    let _ = writeln!(x, "    <CreationAuthor>{}</CreationAuthor>", esc(&t.author));
    if !t.description.is_empty() {
        let _ = writeln!(x, "    <Description>{}</Description>", esc(&t.description));
    }
    x.push_str("  </Topic>\n");
    let vp = viewpoint_guid(&t.guid);
    for (i, c) in t.comments.iter().enumerate() {
        let guid = guid_text(u128::from_str_radix(&vp.replace('-', ""), 16).unwrap_or(0) ^ ((i as u128 + 2) << 64));
        let _ = writeln!(x, "  <Comment Guid=\"{guid}\">");
        let _ = writeln!(x, "    <Date>{}</Date>", esc(&c.date));
        let _ = writeln!(x, "    <Author>{}</Author>", esc(&c.author));
        let _ = writeln!(x, "    <Comment>{}</Comment>", esc(&c.text));
        let _ = writeln!(x, "    <Viewpoint Guid=\"{vp}\"/>");
        x.push_str("  </Comment>\n");
    }
    let _ = writeln!(x, "  <Viewpoints Guid=\"{vp}\">\n    <Viewpoint>viewpoint.bcfv</Viewpoint>\n  </Viewpoints>");
    x.push_str("</Markup>\n");
    x
}

fn viewpoint(t: &Topic) -> String {
    let mut x = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    let _ = writeln!(x, "<VisualizationInfo Guid=\"{}\">", viewpoint_guid(&t.guid));
    x.push_str("  <Components>\n    <Selection>\n");
    for c in &t.components {
        let _ = writeln!(x, "      <Component IfcGuid=\"{}\"/>", esc(c));
    }
    x.push_str("    </Selection>\n    <Visibility DefaultVisibility=\"true\"/>\n  </Components>\n");
    if let Some(c) = &t.camera {
        x.push_str("  <PerspectiveCamera>\n    ");
        x.push_str(&point("CameraViewPoint", c.position));
        x.push_str("\n    ");
        x.push_str(&point("CameraDirection", c.direction));
        x.push_str("\n    ");
        x.push_str(&point("CameraUpVector", c.up));
        let _ = write!(x, "\n    <FieldOfView>{}</FieldOfView>\n  </PerspectiveCamera>\n", c.field_of_view);
    }
    x.push_str("</VisualizationInfo>\n");
    x
}

/// A BCF 2.1 file of `topics` for the project named `project` (its id `project_id`).
pub fn write(project_id: &str, project: &str, topics: &[Topic]) -> Vec<u8> {
    let mut zip = ZipWriter::default();
    zip.add(
        "bcf.version",
        b"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<Version VersionId=\"2.1\">\n  <DetailedVersion>2.1</DetailedVersion>\n</Version>\n",
    );
    let bcfp = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<ProjectExtension>\n  <Project ProjectId=\"{}\">\n    <Name>{}</Name>\n  </Project>\n  <ExtensionSchema></ExtensionSchema>\n</ProjectExtension>\n",
        esc(project_id),
        esc(project)
    );
    zip.add("project.bcfp", bcfp.as_bytes());
    for t in topics {
        zip.add(&format!("{}/markup.bcf", t.guid), markup(t).as_bytes());
        zip.add(&format!("{}/viewpoint.bcfv", t.guid), viewpoint(t).as_bytes());
    }
    zip.finish()
}

/// A ZIP archive built in memory, its entries deflated.
#[derive(Default)]
struct ZipWriter {
    out: Vec<u8>,
    central: Vec<u8>,
    count: u16,
}

/// 1980-01-01 00:00 in MS-DOS form: entries carry no real time.
const DOS_DATE: u16 = (1 << 5) | 1;

impl ZipWriter {
    fn add(&mut self, name: &str, data: &[u8]) {
        let packed = cc_skp::deflate::deflate_raw(data, 6);
        let crc = cc_skp::zip::crc32(data);
        let offset = self.out.len() as u32;
        let name = name.as_bytes();
        let u16le = |v: &mut Vec<u8>, n: u16| v.extend_from_slice(&n.to_le_bytes());
        let u32le = |v: &mut Vec<u8>, n: u32| v.extend_from_slice(&n.to_le_bytes());
        // Local header: version 2.0, UTF-8 names (bit 11), deflate.
        let o = &mut self.out;
        u32le(o, 0x0403_4b50);
        u16le(o, 20);
        u16le(o, 1 << 11);
        u16le(o, 8);
        u16le(o, 0);
        u16le(o, DOS_DATE);
        u32le(o, crc);
        u32le(o, packed.len() as u32);
        u32le(o, data.len() as u32);
        u16le(o, name.len() as u16);
        u16le(o, 0);
        o.extend_from_slice(name);
        o.extend_from_slice(&packed);
        let c = &mut self.central;
        u32le(c, 0x0201_4b50);
        u16le(c, 20);
        u16le(c, 20);
        u16le(c, 1 << 11);
        u16le(c, 8);
        u16le(c, 0);
        u16le(c, DOS_DATE);
        u32le(c, crc);
        u32le(c, packed.len() as u32);
        u32le(c, data.len() as u32);
        u16le(c, name.len() as u16);
        u16le(c, 0);
        u16le(c, 0);
        u16le(c, 0);
        u16le(c, 0);
        u32le(c, 0);
        u32le(c, offset);
        c.extend_from_slice(name);
        self.count = self.count.saturating_add(1);
    }

    fn finish(mut self) -> Vec<u8> {
        let start = self.out.len() as u32;
        let size = self.central.len() as u32;
        self.out.extend_from_slice(&self.central);
        let o = &mut self.out;
        o.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
        o.extend_from_slice(&[0, 0, 0, 0]);
        o.extend_from_slice(&self.count.to_le_bytes());
        o.extend_from_slice(&self.count.to_le_bytes());
        o.extend_from_slice(&size.to_le_bytes());
        o.extend_from_slice(&start.to_le_bytes());
        o.extend_from_slice(&[0, 0]);
        self.out
    }
}

fn text_of(node: roxmltree::Node, tag: &str) -> String {
    node.children().find(|c| c.has_tag_name(tag)).and_then(|c| c.text()).unwrap_or("").trim().to_string()
}

fn point_of(node: roxmltree::Node, tag: &str) -> Option<DVec3> {
    let p = node.children().find(|c| c.has_tag_name(tag))?;
    let v = |t: &str| text_of(p, t).parse::<f64>().ok().filter(|x| x.is_finite());
    Some(DVec3::new(v("X")?, v("Y")?, v("Z")?))
}

fn parse_markup(text: &str, t: &mut Topic) -> Result<(), String> {
    let doc = roxmltree::Document::parse(text).map_err(|e| e.to_string())?;
    let root = doc.root_element();
    let topic = root.children().find(|c| c.has_tag_name("Topic")).ok_or("a markup with no topic")?;
    t.guid = topic.attribute("Guid").unwrap_or(&t.guid).to_string();
    t.topic_type = topic.attribute("TopicType").unwrap_or("").to_string();
    t.status = topic.attribute("TopicStatus").unwrap_or("").to_string();
    t.title = text_of(topic, "Title");
    t.description = text_of(topic, "Description");
    t.author = text_of(topic, "CreationAuthor");
    t.date = text_of(topic, "CreationDate");
    for c in root.children().filter(|c| c.has_tag_name("Comment")) {
        t.comments.push(Comment {
            date: text_of(c, "Date"),
            author: text_of(c, "Author"),
            text: text_of(c, "Comment"),
        });
    }
    Ok(())
}

fn parse_viewpoint(text: &str, t: &mut Topic) -> Result<(), String> {
    let doc = roxmltree::Document::parse(text).map_err(|e| e.to_string())?;
    for c in doc.descendants().filter(|n| n.has_tag_name("Component")) {
        // Selected components (and, in BCF 2.0, any listed with `Selected`).
        let selected = c.parent().is_some_and(|p| p.has_tag_name("Selection"))
            || c.attribute("Selected").is_some_and(|s| s.eq_ignore_ascii_case("true"));
        if let Some(g) = c.attribute("IfcGuid").filter(|_| selected)
            && t.components.len() < MAX_COMPONENTS
            && !t.components.iter().any(|x| x == g)
        {
            t.components.push(g.to_string());
        }
    }
    let camera = doc.descendants().find(|n| n.has_tag_name("PerspectiveCamera") || n.has_tag_name("OrthogonalCamera"));
    if let Some(cam) = camera
        && let (Some(position), Some(direction), Some(up)) =
            (point_of(cam, "CameraViewPoint"), point_of(cam, "CameraDirection"), point_of(cam, "CameraUpVector"))
    {
        let fov = text_of(cam, "FieldOfView").parse::<f64>().ok().filter(|f| f.is_finite() && *f > 0.0 && *f < 180.0);
        t.camera = Some(Camera { position, direction, up, field_of_view: fov.unwrap_or(60.0) });
    }
    Ok(())
}

/// The topics of a BCF file (2.0, 2.1 or 3.0), in the order of their
/// folders. A topic's first viewpoint gives its components and camera.
pub fn read(data: &[u8]) -> Result<Vec<Topic>, String> {
    let zip = cc_skp::zip::ZipArchive::new(data).map_err(|e| format!("not a BCF file: {e}"))?;
    let mut entries = Vec::new();
    for i in 0..zip.len() {
        let index = u32::try_from(i).map_err(|_| "too many entries")?;
        let stat = zip.stat(index).map_err(|e| e.to_string())?;
        entries.push((stat.filename_str().replace('\\', "/"), index, stat.uncomp_size));
    }
    let extract = |index: u32, size: u64| -> Result<String, String> {
        if size > MAX_ENTRY {
            return Err("an entry is too large".into());
        }
        let bytes = zip.extract(index).map_err(|e| e.to_string())?;
        Ok(String::from_utf8_lossy(&bytes).trim_start_matches('\u{feff}').to_string())
    };
    let mut topics = Vec::new();
    let mut markups: Vec<&(String, u32, u64)> = entries.iter().filter(|e| e.0.ends_with("/markup.bcf")).collect();
    markups.sort_by(|a, b| a.0.cmp(&b.0));
    for (name, index, size) in markups {
        if topics.len() >= MAX_TOPICS {
            break;
        }
        let folder = name.trim_end_matches("markup.bcf");
        let mut t = Topic { guid: folder.trim_end_matches('/').to_string(), ..Topic::default() };
        parse_markup(&extract(*index, *size)?, &mut t)?;
        // The viewpoint the markup names first, else the default file.
        let viewpoint = entries
            .iter()
            .filter(|e| e.0.starts_with(folder) && e.0.ends_with(".bcfv"))
            .min_by_key(|e| (e.0 != format!("{folder}viewpoint.bcfv"), e.0.clone()));
        if let Some((_, vi, vs)) = viewpoint {
            parse_viewpoint(&extract(*vi, *vs)?, &mut t)?;
        }
        topics.push(t);
    }
    if topics.is_empty() && !entries.iter().any(|e| e.0 == "bcf.version") {
        return Err("not a BCF file: no topics and no bcf.version".into());
    }
    Ok(topics)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn topics_round_trip() {
        let t = Topic {
            guid: guid_text(0x1234_5678_9abc_def0_1234_5678_9abc_def0),
            title: "Pipe <x> beam & co".into(),
            status: "Open".into(),
            topic_type: "Clash".into(),
            description: "depth 0.1 m".into(),
            author: "a@b".into(),
            date: "2026-12-20T00:00:00Z".into(),
            comments: vec![Comment {
                date: "2026-12-20T00:00:00Z".into(),
                author: "a@b".into(),
                text: "move it".into(),
            }],
            components: vec!["0abcdefghijklmnopqrstu".into(), "1abcdefghijklmnopqrstu".into()],
            camera: Some(Camera::looking_at(DVec3::new(1.0, 2.0, 3.0), 5.0)),
        };
        let file = write("p", "Project", std::slice::from_ref(&t));
        let back = read(&file).unwrap();
        assert_eq!(back.len(), 1);
        let b = &back[0];
        assert_eq!((b.guid.as_str(), b.title.as_str(), b.status.as_str()), (t.guid.as_str(), t.title.as_str(), "Open"));
        assert_eq!(b.comments, t.comments);
        assert_eq!(b.components, t.components);
        let (c, d) = (b.camera.as_ref().unwrap(), t.camera.as_ref().unwrap());
        assert!((c.position - d.position).length() < 1e-9 && (c.up - d.up).length() < 1e-9);
        assert!(read(b"not a zip").is_err());
    }
}
