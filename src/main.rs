use ara1615::*;
use std::io::{Read,Write};
use std::net::TcpListener;
fn print_vals(v:&[f64;4]){ let vals=calculate(v); for i in 0..5 { println!("  {} = {:.4} {}",OUTPUT_KEYS[i],vals[i],OUTPUT_UNITS[i]); } }
fn json_vals(v:&[f64;5])->String{ format!("[{:.6},{:.6},{:.6},{:.6},{:.6}]",v[0],v[1],v[2],v[3],v[4]) }
fn serve(){ let listener=TcpListener::bind("127.0.0.1:16150").expect("bind"); println!("http://127.0.0.1:16150");
 for stream in listener.incoming() { if let Ok(mut st)=stream { handle(&mut st); } } }
fn handle(st:&mut std::net::TcpStream){ let mut buf=[0u8;8192]; let n=st.read(&mut buf).unwrap_or(0); let req=String::from_utf8_lossy(&buf[..n]).to_string();
 let (code,ctype,body)=if req.starts_with("GET /api/health") { (200,"application/json",r#"{"ok":true,"agente":"ara1615","porta":16150}"#.to_string()) }
 else if req.starts_with("GET /api/demo") { (200,"application/json",format!(r#"{{"input":{{"{}":{},"{}":{},"{}":{},"{}":{}}},"values":{}}}"#,FIELD_KEYS[0],DEFAULTS[0],FIELD_KEYS[1],DEFAULTS[1],FIELD_KEYS[2],DEFAULTS[2],FIELD_KEYS[3],DEFAULTS[3],json_vals(&demo_values()))) }
 else if req.starts_with("POST /api/calculate") { let body=req.split("\r\n\r\n").nth(1).unwrap_or("");
   match parse_input(body) { Ok(v)=>(200,"application/json",format!(r#"{{"values":{}}}"#,json_vals(&calculate(&v)))), Err(e)=>(400,"text/plain",e) } }
 else if req.starts_with("GET / ")||req.starts_with("GET / HTTP") { (200,"text/html; charset=utf-8",page().to_string()) }
 else { (404,"text/plain","not found".to_string()) };
 let resp=format!("HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",code,ctype,body.len(),body);
 let _=st.write_all(resp.as_bytes()); }
fn main(){ let raw:Vec<String>=std::env::args().skip(1).collect(); let mut args:Vec<String>=Vec::new(); let mut i=0;
 while i<raw.len() { if raw[i]=="--lang" { i+=2; } else { args.push(raw[i].clone()); i+=1; } }
 let cmd=args.get(0).map(|s|s.as_str()).unwrap_or("demo");
 match cmd {
  "--version"|"version"=>println!("ara1615 1.0.0"),
  "demo"=>{ println!("ARA 1615 Friction and Inclines Lab — demo (2026-12-18)"); print_vals(&DEFAULTS); }
  "calculate"|"analyze"=>{ let path=args.get(1).expect("usage: calculate exemplo/input.json");
    let text=std::fs::read_to_string(path).expect("read input"); let v=parse_input(&text).expect("valid input"); print_vals(&v); }
  "grafico"=>{ let out=args.get(1).map(|s|s.as_str()).unwrap_or("assets/grafico.svg"); std::fs::write(out,grafico_svg()).expect("write chart"); }
  "serve"=>serve(),
  _=>{ eprintln!("commands: demo|calculate|grafico|serve|--version"); std::process::exit(2); }
 } }
