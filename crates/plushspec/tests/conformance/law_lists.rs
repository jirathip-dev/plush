const OWED: [&str; 27] = [
    "crates/plush-animalese/src/{lib,synth,viseme}.rs",
    "crates/plush-loom/src/articulated/{mod,quadruped,shape,species,standard}.rs",
    "crates/plush-loom/src/{blend,cache,expression,face,field,footing,gear,gesture,ground,leg}.rs",
    "crates/plush-loom/src/{lib,loadout,marks,material,portrait,reaction,talk}.rs",
    "crates/plush-sewn/src/cloth/{cut,cuts,drape,ends,hang,hide,lap,posed,share,shell,tear}.rs",
    "crates/plush-sewn/src/cloth/{wing,woven}.rs",
    "crates/plush-sewn/src/doll/{hair,loose,mod}.rs",
    "crates/plush-sewn/src/face/{brows,features,lips,mask,mouth,moves,nose}.rs",
    "crates/plush-sewn/src/fleece/{film,hard,lay,mod,reach,strand,tuft}.rs",
    "crates/plush-sewn/src/hard/{kite_shield,made,pauldrons,round_shield,tall_hat}.rs",
    "crates/plush-sewn/src/needle/{chart,goods,kit,sheet,thread}.rs",
    "crates/plush-sewn/src/pattern/{antenna,beak,bone,build,ears,hair,human,marks,mod,patch}.rs",
    "crates/plush-sewn/src/pattern/{piece,reach,shape,snout,spines,tail,wings}.rs",
    "crates/plush-sewn/src/stuff/{fabrics,palette,weave,wool}.rs",
    "crates/plush-sewn/src/stuff/weave/{looks}.rs",
    "crates/plush-sewn/src/toy/{again,baking,bend,contact,dent,draw,ease,finish,follow,half}.rs",
    "crates/plush-sewn/src/toy/{hull,late,leave,limb,marks,mod,mount,outfit,patches,pile,place}.rs",
    "crates/plush-sewn/src/toy/{poser,probe,record,search,settle,sewing,side,stand,stiff}.rs",
    "crates/plush-sewn/src/toy/{surface,tip,way}.rs",
    "crates/plushspec/src/bin/{plush-convert}.rs",
    "crates/plushspec/src/body/{builtins,code,expr,inputs,ir,lower,math_tests,mod,model,posed}.rs",
    "crates/plushspec/src/body/{program,resolve,sample,typing}.rs",
    "crates/plushspec/src/convert/{outfit_v2,plush_v2,scene_v1}.rs",
    "crates/plushspec/src/{error,looks,motion,outfit,plush,prop,scene}.rs",
    "crates/plushspec/src/motion/{file,grid,number}.rs",
    "crates/plushspec/src/rig/{overlay,skeleton}.rs",
    "crates/plushspec/src/walk/{foot,ground,mod,stand}.rs",
];

pub(crate) fn owed() -> Vec<String> {
    let each = OWED.iter().flat_map(|row| {
        let (folder, names) = row.split_once('{').unwrap_or((row, ""));
        let names = names.trim_end_matches("}.rs").split(',');
        names.map(move |name| format!("{folder}{name}.rs"))
    });
    each.collect()
}
