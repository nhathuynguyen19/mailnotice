use std::time::Duration;

pub const MAX_POPUP_BODY_CHARS: usize = 500;
pub const MAX_POPUP_SUBJECT_CHARS: usize = 120;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config { pub host: String, pub username: String, pub password: String }

fn json_string(input: &str, key: &str) -> Option<String> {
    let pat = format!("\"{key}\"");
    let mut rest = &input[input.find(&pat)? + pat.len()..];
    rest = rest.trim_start().strip_prefix(':')?.trim_start();
    let mut chars = rest.strip_prefix('"')?.chars();
    let mut out = String::new();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => match chars.next()? {
                'n' => out.push('\n'), 't' => out.push('\t'), 'r' => out.push('\r'),
                '"' => out.push('"'), '\\' => out.push('\\'), '/' => out.push('/'),
                'u' => { let hex: String = chars.by_ref().take(4).collect();
                    out.push(char::from_u32(u32::from_str_radix(&hex,16).ok()?).unwrap_or('\u{fffd}')); }
                other => out.push(other),
            },
            c => out.push(c),
        }
    }
    None
}
pub fn parse_config(input: &str) -> Result<Config, String> {
    let get = |k:&str| json_string(input,k).filter(|v|!v.trim().is_empty())
        .ok_or_else(|| format!("config missing {k}"));
    Ok(Config{host:get("host")?,username:get("username")?,password:get("password")?})
}
pub fn backoff_delay(attempt: u32) -> Duration {
    let secs = 5u64.saturating_mul(2u64.saturating_pow(attempt.min(6))).min(300);
    Duration::from_secs(secs)
}
pub fn truncate_chars(s:&str,max:usize)->String{
    if s.chars().count()<=max {return s.to_string();}
    let mut out:String=s.chars().take(max.saturating_sub(1)).collect(); out.push('…'); out
}
fn strip_urls(line:&str)->String{
    let mut out=String::new(); let mut rest=line;
    loop {
        let pos=["http://","https://","www."].iter().filter_map(|p|rest.find(p)).min();
        let Some(pos)=pos else {out.push_str(rest);break};
        out.push_str(&rest[..pos]); out.push_str("[Link]");
        let tail=&rest[pos..]; let end=tail.find(char::is_whitespace).unwrap_or(tail.len());
        rest=&tail[end..];
    } out
}
pub fn html_to_text(html:&str)->String{
    let mut s=html.to_string();
    for tag in ["script","style"] {
        loop { let lower=s.to_lowercase();
            let Some(a)=lower.find(&format!("<{tag}")) else{break};
            let Some(b)=lower[a..].find(&format!("</{tag}>")) else{break};
            s.replace_range(a..a+b+tag.len()+3," "); }
    }
    let mut out=String::new(); let mut in_tag=false;
    for c in s.chars(){ match c{'<'=>{in_tag=true;out.push('\n');}'>'=>in_tag=false,c if !in_tag=>out.push(c),_=>{}} }
    out.replace("&nbsp;"," ").replace("&amp;","&").replace("&lt;","<")
       .replace("&gt;",">").replace("&quot;","\"").replace("&#39;","'")
}
pub fn clean_content(text:&str)->String{
    let mut lines:Vec<String>=Vec::new();
    for raw in text.lines(){
        let line=raw.trim();
        let lower=line.to_lowercase();
        if line=="--"||line=="-- "||lower.starts_with("sent from my ")
            ||lower.starts_with("get outlook for") {break;}
        if line.starts_with('>') {continue;}
        if lower.starts_with("on ")&&lower.ends_with("wrote:") {break;}
        if lower.contains("unsubscribe")||lower.starts_with("this email was sent")
            ||lower.starts_with("you received this") {continue;}
        if line.len()>=3&&line.chars().all(|c|"-=_*".contains(c)) {continue;}
        let cleaned=strip_urls(line).split_whitespace().collect::<Vec<_>>().join(" ");
        if !cleaned.is_empty() && lines.last()!=Some(&cleaned){lines.push(cleaned);}
    }
    truncate_chars(&lines.join("\n"),MAX_POPUP_BODY_CHARS)
}
pub struct ParsedMail{pub subject:String,pub body:String}
pub fn parse_mail(raw:&[u8])->ParsedMail{
    match mail_parser::MessageParser::default().parse(raw){
        Some(msg)=>{
            let subject=msg.subject().unwrap_or("(no subject)").to_string();
            let body=msg.body_text(0).map(|c|c.into_owned())
                .filter(|b|!b.trim().is_empty())
                .or_else(||msg.body_html(0).map(|c|html_to_text(&c)))
                .unwrap_or_default();
            ParsedMail{subject:truncate_chars(subject.trim(),MAX_POPUP_SUBJECT_CHARS),
                       body:clean_content(&body)}
        }
        None=>ParsedMail{subject:"(unreadable mail)".into(),body:String::new()},
    }
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test] fn config_ok(){let c=parse_config(r#"{"host":"imap.gmail.com","username":"a@b.c","password":"x\"y"}"#).unwrap();
   assert_eq!(c.host,"imap.gmail.com");assert_eq!(c.password,"x\"y");}
 #[test] fn config_missing(){assert!(parse_config("{}").is_err());}
 #[test] fn backoff_caps(){assert_eq!(backoff_delay(0).as_secs(),5);assert_eq!(backoff_delay(99).as_secs(),300);}
 #[test] fn clean_signature_quote_footer(){
   let s="Hello   world https://example.com/x\n> old\nOn Mon, A wrote:\nquoted\n-- \nSig\nUnsubscribe";
   assert_eq!(clean_content(s),"Hello world [Link]");}
 #[test] fn clean_limits(){assert!(clean_content(&"a ".repeat(1000)).chars().count()<=500);}
 #[test] fn html_fallback(){assert_eq!(clean_content(&html_to_text("<p>Hi &amp; bye</p><script>x</script>")),"Hi & bye");}
 #[test] fn malformed_mail(){let m=parse_mail(b"not a mail at all \xff\xfe");assert!(!m.subject.is_empty());}
 #[test] fn encoded_header_and_html_only(){
   let raw=b"Subject: =?UTF-8?B?W2luZm9dIFRlc3Q=?=\r\nContent-Type: text/html; charset=utf-8\r\n\r\n<p>Xin chao</p>";
   let m=parse_mail(raw);assert!(m.subject.contains("Test"));assert_eq!(m.body,"Xin chao");}
 #[test] fn charset_body(){
   let raw="Subject: Hi\r\nContent-Type: text/plain; charset=iso-8859-1\r\nContent-Transfer-Encoding: quoted-printable\r\n\r\ncaf=E9".as_bytes();
   assert_eq!(parse_mail(raw).body,"café");}
}
