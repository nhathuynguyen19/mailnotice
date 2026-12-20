use mailnotice::*;
use std::{env,fs,io::{self,Write},path::PathBuf,process::Command,thread,time::Duration};

fn config_path()->PathBuf{
    if let Some(p)=env::args().skip_while(|a|a!="--config").nth(1){return p.into();}
    if let Ok(p)=env::var("MAILNOTICE_CONFIG"){return p.into();}
    PathBuf::from("config.json")
}
fn wait_config(path:&PathBuf)->Config{
    let mut warned=false;
    loop{
        match fs::read_to_string(path).map_err(|e|e.to_string()).and_then(|s|parse_config(&s)){
            Ok(c)=>return c,
            Err(e)=>{if !warned{eprintln!("[INFO] Waiting for valid {} ({e}); run mailnotice-config",path.display());warned=true;}
                     thread::sleep(Duration::from_secs(3));}
        }
    }
}
fn popup(subject:&str,body:&str){
    let _=Command::new("notify-send").args(["--app-name=MailNotice","--expire-time=0",subject,body]).status();
    let _=Command::new("paplay").arg("/usr/share/sounds/freedesktop/stereo/message.oga").spawn();
}
fn run_once(cfg:&Config,last_uid:&mut u32)->Result<(),String>{
    let tls=native_tls::TlsConnector::builder().build().map_err(|e|e.to_string())?;
    let client=imap::connect((cfg.host.as_str(),993),&cfg.host,&tls).map_err(|e|e.to_string())?;
    let mut session=client.login(&cfg.username,&cfg.password).map_err(|(e,_)|e.to_string())?;
    let mailbox=session.select("INBOX").map_err(|e|e.to_string())?;
    if *last_uid==0 {*last_uid=mailbox.uid_next.unwrap_or(1).saturating_sub(1);}
    loop{
        // Per-message isolation: a bad fetch/parse logs and the loop continues.
        match session.uid_search(format!("UID {}:*",last_uid.saturating_add(1))){
            Ok(uids)=>{let since=*last_uid; for uid in uids.into_iter().filter(|u|*u>since){
                match session.uid_fetch(uid.to_string(),"RFC822"){
                    Ok(fetches)=>for f in fetches.iter(){
                        if let Some(raw)=f.body(){let m=parse_mail(raw);popup(&m.subject,&m.body);}
                    },
                    Err(e)=>eprintln!("[WARN] fetch uid {uid} failed: {e}"),
                }
                *last_uid=uid;
            }},
            Err(e)=>return Err(e.to_string()),
        }
        let idle=session.idle().map_err(|e|e.to_string())?;
        idle.wait_with_timeout(Duration::from_secs(500)).map_err(|e|e.to_string())?;
    }
}
fn config_cmd(path:&PathBuf)->io::Result<()>{
    let prompt=|label:&str|->io::Result<String>{print!("{label}");io::stdout().flush()?;
        let mut s=String::new();io::stdin().read_line(&mut s)?;Ok(s.trim().to_string())};
    let host=prompt("IMAP Host: ")?;let username=prompt("Username: ")?;
    eprint!("App password (input visible in this terminal): ");
    let password=prompt("")?;
    let esc=|s:&str|s.replace('\\',"\\\\").replace('"',"\\\"");
    fs::write(path,format!("{{\n    \"host\": \"{}\",\n    \"username\": \"{}\",\n    \"password\": \"{}\"\n}}\n",esc(&host),esc(&username),esc(&password)))?;
    #[cfg(unix)]{use std::os::unix::fs::PermissionsExt;
        let _=fs::set_permissions(path,fs::Permissions::from_mode(0o600));}
    println!("[INFO] Saved configuration to {}",path.display());Ok(())
}
fn main(){
    let arg=env::args().nth(1).unwrap_or_default();
    let path=config_path();
    match arg.as_str(){
        "config"=>{if let Err(e)=config_cmd(&path){eprintln!("[ERROR] {e}");std::process::exit(1);}}
        "help"|"--help"|"-h"=>println!("MailNotice\n  mailnotice-config  Set IMAP host / username / app password\n  mailnotice-help    Show this help\n  systemctl --user status mailnotice\n  journalctl --user -u mailnotice -f\n  systemctl --user restart mailnotice\n  Uninstall: ./uninstall.sh"),
        "test-popup"=>popup("MailNotice test","Notifications are working."),
        _=>{
            let cfg=wait_config(&path);let mut last_uid=0u32;let mut attempt=0u32;
            loop{
                match run_once(&cfg,&mut last_uid){
                    Ok(())=>attempt=0,
                    Err(e)=>{let d=backoff_delay(attempt);attempt=attempt.saturating_add(1);
                        eprintln!("[ERROR] {e}; reconnecting in {}s",d.as_secs());thread::sleep(d);}
                }
            }
        }
    }
}
