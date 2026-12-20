use super::*;
use std::time::Instant;

struct Case {
    goal: &'static str,
    // Path, source template, broken expression and allowed variable names.
    edits: &'static [(&'static str, &'static str, &'static str, &'static str)],
    tests: &'static str,
}

const BOUNDARY: Case = Case {
    goal: "A reservation is active from its opening tick through its closing tick, including a single-tick reservation. Repair only the boolean expression.",
    edits: &[(
        "src/main.rs",
        "fn active(now:i32,open:i32,close:i32)->bool { EXPR }",
        "now >= open && now < close",
        "now open close",
    )],
    tests: r#"
#[test] fn preservation(){assert!(active(5,4,7));assert!(!active(3,4,7));assert!(!active(9,4,7));}
#[test] fn regression(){assert!(active(7,4,7));assert!(active(0,0,0));}
#[test] fn sweep(){for lo in -3..4 {for hi in lo..5 {for t in -5..7 {assert_eq!(active(t,lo,hi),(lo..=hi).contains(&t));}}}}
"#,
};
const FUNCTIONS: Case = Case {
    goal: "A crate holds a fixed number of units. Estimate unallocated units after packing as many complete crates as possible. Repair only the final arithmetic expression. All quantities are nonnegative and width is positive.",
    edits: &[(
        "src/main.rs",
        "fn crates(units:i32,width:i32)->i32{units/width}\nfn allocated(count:i32,width:i32)->i32{count*width}\nfn loose(units:i32,width:i32)->i32{let count=crates(units,width); let used=allocated(count,width); EXPR}",
        "units - count",
        "units width count used",
    )],
    tests: r#"
#[test] fn preservation(){assert_eq!(loose(3,7),3);assert_eq!(loose(6,1),0);}
#[test] fn regression(){assert_eq!(loose(17,5),2);}
#[test] fn sweep(){for n in 0..65 {for k in 1..10 {assert_eq!(loose(n,k),n%k);}}}
"#,
};
const MULTI: Case = Case {
    goal: "A JSON event carries elapsed seconds. Convert whole minutes to elapsed seconds in the encoder. In the reader report the number of complete 15-second intervals in the event, including events from other encoders. Repair just the selected integer expression.",
    edits: &[
        (
            "src/dispatch.rs",
            r#"pub fn encode(minutes:i32)->String{let seconds=EXPR; serde_json::json!({"elapsed":seconds}).to_string()}"#,
            "minutes * 30",
            "minutes",
        ),
        (
            "src/source.rs",
            r#"pub fn intervals(event:&str)->i32{let v:serde_json::Value=serde_json::from_str(event).unwrap();let seconds=v["elapsed"].as_i64().unwrap() as i32; EXPR}"#,
            "seconds / 10",
            "seconds",
        ),
    ],
    tests: r#"
mod dispatch;
mod source;
#[test] fn preservation(){assert_eq!(source::intervals(&dispatch::encode(0)),0);assert_eq!(source::intervals("{\"elapsed\":8}"),0);}
#[test] fn regression(){assert_eq!(source::intervals(&dispatch::encode(3)),12);}
#[test] fn sweep(){
 for n in 0..40 {
 let event=dispatch::encode(n);
 assert_eq!(serde_json::from_str::<serde_json::Value>(&event).unwrap()["elapsed"],n*60);
 assert_eq!(source::intervals(&event),n*4);
 }
 for s in 0..150 {assert_eq!(source::intervals(&serde_json::json!({"elapsed":s}).to_string()),s/15);}
}
"#,
};

fn permitted(expr: &str, names: &str) -> bool {
    !expr.is_empty()
        && expr.len() <= 120
        && expr
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b" +-*/%&|<>=()".contains(&b))
        && !["//", "/*", "*/", "<<", ">>"]
            .iter()
            .any(|s| expr.contains(s))
        && expr.split(|c: char| !c.is_ascii_alphanumeric()).all(|x| {
            x.is_empty() || names.split_whitespace().any(|n| x == n) || x.parse::<u16>().is_ok()
        })
}

async fn evaluate(c: &Case, exprs: &[String]) -> Result<Value> {
    let multi = c.edits.len() > 1;
    let mut files = json!({});
    let sources = if multi {
        crate_check::DEPENDENCY_SOURCES
    } else {
        crate_check::SOURCES
    };
    for (path, content) in sources {
        files[path] = json!(if path.starts_with("Cargo.") {
            content
        } else if path == "src/bin/ce_gate.rs" {
            "fn main(){}"
        } else {
            ""
        });
    }
    assert_eq!(exprs.len(), c.edits.len());
    for ((path, template, _, names), expr) in c.edits.iter().zip(exprs) {
        assert!(permitted(expr, names));
        files[*path] = json!(template.replace("EXPR", expr));
    }
    if multi {
        files["src/lib.rs"] = json!(c.tests);
    } else {
        files["src/main.rs"] = json!(format!(
            "{}\nfn main(){{}}\n{}",
            files["src/main.rs"].as_str().unwrap(),
            c.tests
        ));
    }
    crate_check::check_trial(files).await
}

async fn trial(c: Case) -> Result<()> {
    let start = Instant::now();
    let broken = c.edits.iter().map(|e| e.2.to_owned()).collect::<Vec<_>>();
    let report = evaluate(&c, &broken).await?;
    assert_eq!(report["failed"], json!(["regression", "sweep"]));
    assert!(
        report["failed"]
            .as_array()
            .unwrap()
            .contains(&json!("regression"))
    );
    println!("Baseline {} in {:?}", report, start.elapsed());
    let refs = c
        .edits
        .iter()
        .map(|(path, template, bad, _)| json!({"path":path,"text":template.replace("EXPR",bad)}))
        .collect::<Vec<_>>();
    let mut proposed = vec![];
    for &(path, template, bad, names) in c.edits {
        let line = template.split_once("EXPR").unwrap().0.matches('\n').count() + 1;
        let prompt = repair_prompt(
            &json!({"file":path,"line":line,"from":bad}),
            c.goal,
            &[json!({"replacement":bad,"result":report})],
            &refs,
        );
        assert!(prompt.len() <= 4096);
        let before = Instant::now();
        let answer = inference::suggest(&prompt, &models::Pin::default()).await?;
        let expr = answer.trim();
        println!(
            "{} model time {:?}, question={}, valid={}, repeated={}",
            path,
            before.elapsed(),
            expr.starts_with("QUESTION"),
            permitted(expr, names),
            expr == bad
        );
        if !permitted(expr, names) || expr == bad {
            return Err("no distinct scoped expression".into());
        }
        proposed.push(expr.to_owned());
    }
    let result = evaluate(&c, &proposed).await?;
    println!("Recheck {} after {:?}", result, start.elapsed());
    assert_eq!(result["ok"], true);
    Ok(())
}
#[test]
fn reject_non_expressions() {
    for s in [
        "",
        "include!(path)",
        "x;",
        "x //",
        "x /*",
        "y",
        "x = f()",
        "x << 2",
    ] {
        assert!(!permitted(s, "x"));
    }
}
#[tokio::test]
#[ignore = "local model and disposable Windows AppContainer"]
async fn boundary() -> Result<()> {
    trial(BOUNDARY).await
}
#[tokio::test]
#[ignore = "local model and disposable Windows AppContainer"]
async fn functions() -> Result<()> {
    trial(FUNCTIONS).await
}
#[tokio::test]
#[ignore = "local model and disposable Windows AppContainer"]
async fn multi() -> Result<()> {
    trial(MULTI).await
}
