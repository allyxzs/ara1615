use ara1615::*;
#[test] fn demo_known(){ assert!((demo_values()[0]-(84.9570921113)).abs()<1e-6); }
#[test] fn validation(){ let mut v=DEFAULTS; v[0]=-99999.0; assert!(validate(&v).is_err()); }
#[test] fn chart_deterministic(){ assert_eq!(grafico_svg(),grafico_svg()); assert!(grafico_svg().contains("#f472b6")); }
#[test] fn trilingual_page(){ let p=page();
 for x in ["data-lang=\"en\"","data-lang=\"pt\"","data-lang=\"es\"","localStorage"] { assert!(p.contains(x),"missing {}",x); }
 // same key set: count occurrences of each key pattern in the three dictionaries
 for k in ["title","slogan","inputs","calculate","results","f0","f3","o0","o4"] {
   assert_eq!(p.matches(&format!("\"{}\":",k)).count(),3,"key {} must appear in en/pt/es",k); } }
#[test] fn readmes_linked(){ for f in ["README.md","README.pt-BR.md","README.es.md"] {
  let t=std::fs::read_to_string(format!("{}/{}",env!("CARGO_MANIFEST_DIR"),f)).unwrap();
  assert!(t.contains("README.pt-BR.md")&&t.contains("README.es.md")); } }
#[test] fn parse_example(){ let v=parse_input("{\"massKg\": 10, \"angleDeg\": 30, \"muStatic\": 0.6, \"muKinetic\": 0.4}").unwrap(); assert_eq!(v,DEFAULTS); }
