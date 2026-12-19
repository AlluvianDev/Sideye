use crate::{apps::Window, layout::Rect};
use std::process::Command;

fn script(code: &str, args: &[&str]) -> Result<String, String> {
    let out = Command::new("/usr/bin/osascript")
        .args(["-l", "JavaScript", "-e", code, "--"])
        .args(args)
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(format!(
            "Allow Accessibility and Automation for Sideye in Privacy & Security. {}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}
pub fn authorize() -> Result<(), String> {
    let trusted = script(
        "Application('System Events').uiElementsEnabled().toString()",
        &[],
    )?;
    if trusted != "true" {
        let _ = Command::new("/usr/bin/open")
            .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility")
            .spawn();
        return Err(
            "Enable Sideye under Privacy & Security → Accessibility, then try again.".into(),
        );
    }
    Ok(())
}
pub fn list() -> Result<Vec<Window>, String> {
    let json = script(
        r#"
 const se=Application('System Events');
 const results=[];
 for (const p of se.applicationProcesses.whose({backgroundOnly:false})()){
  try{
   const name=p.name(), pid=p.unixId();
   if(name.toLowerCase()==='sideye')continue;
   const wins=p.windows();
   for(let i=0;i<wins.length;i++)results.push({id:pid+','+i,app:name,title:wins[i].name()||''});
  }catch(e){}
 }
 JSON.stringify(results)
 "#,
        &[],
    )?;
    serde_json::from_str(&json).map_err(|e| e.to_string())
}
pub fn place(w: &Window, r: Rect) -> Result<(), String> {
    script(
        r#"
 function run(args){
 const id=args[0].split(',').map(Number);
 const p=Application('System Events').applicationProcesses.whose({unixId:id[0]})()[0];
 const win=p.windows()[id[1]];
 if(p.name()!==args[1] || (win.name()||'')!==args[6])throw Error('Window changed');
 const pos=[Number(args[2]),Number(args[3])], size=[Number(args[4]),Number(args[5])];
 if(win.attributes.byName('AXMinimized').value())win.attributes.byName('AXMinimized').value=false;
 win.position=pos;win.size=size;win.position=pos;

 }
 "#,
        &[
            &w.id,
            &w.app,
            &r.x.to_string(),
            &r.y.to_string(),
            &r.w.to_string(),
            &r.h.to_string(),
            &w.title,
        ],
    )?;
    Ok(())
}
pub fn bring_forward(group: &[Window]) -> Result<(), String> {
    let refs: Vec<_> = group
        .iter()
        .rev()
        .map(|w| (&w.id, &w.app, &w.title))
        .collect();
    let payload = serde_json::to_string(&refs).map_err(|e| e.to_string())?;
    script(
        r#"
 function run(args){
 const se=Application('System Events');
 const windows=JSON.parse(args[0]).map(([key,name,title])=>{
   const id=key.split(',').map(Number);
   const p=se.applicationProcesses.whose({unixId:id[0]})()[0];
   if(p.name()!==name) throw Error('App changed');
   const current=p.windows();
   const atIndex=current[id[1]];
   const win=atIndex && (atIndex.name()||'')===title ? atIndex :
     current.find(w=>(w.name()||'')===title);
   if(!win)throw Error('Window changed. Reapply the layout.');
   return win;
 });
 for(const win of windows)win.actions.byName('AXRaise').perform();
 }
 "#,
        &[&payload],
    )?;
    Ok(())
}
pub fn native(name: &str) -> bool {
    Command::new("/usr/bin/open")
        .args(["-a", name])
        .status()
        .is_ok_and(|s| s.success())
}
pub fn web(url: &str) -> Result<(), String> {
    for name in ["Google Chrome", "Microsoft Edge", "Brave Browser"] {
        if Command::new("/usr/bin/open")
            .args(["-na", name, "--args", &format!("--app={url}")])
            .status()
            .is_ok_and(|s| s.success())
        {
            return Ok(());
        }
    }
    Err("Open the site in a separate browser window or install Chrome, Edge or Brave.".into())
}

pub fn frames(scale: f64) -> Result<Vec<(Window, Rect)>, String> {
    let json = script(
        r#"
 const out=[];
 for (const p of Application('System Events').applicationProcesses.whose({backgroundOnly:false})()){
 try{
 const name=p.name(),pid=p.unixId();
 if(name.toLowerCase()==='sideye')continue;
 p.windows().forEach((win,i)=>{try{
 if(win.attributes.byName('AXMinimized').value())return;
 const [x,y]=win.position(),[w,h]=win.size();
 out.push([{id:pid+','+i,app:name,title:win.name()||''},{x,y,w,h}]);
 }catch(e){}});
 }catch(e){}
 }
 JSON.stringify(out)
 "#,
        &[],
    )?;
    let mut frames: Vec<(Window, Rect)> = serde_json::from_str(&json).map_err(|e| e.to_string())?;
    let px = |n: i32| (f64::from(n) * scale).round() as i32;
    for (_, r) in &mut frames {
        *r = Rect {
            x: px(r.x),
            y: px(r.y),
            w: px(r.w),
            h: px(r.h),
        };
    }
    Ok(frames)
}
