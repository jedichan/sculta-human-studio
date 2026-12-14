use super::*;

fn invoke(s: &mut Studio, tool: &str, v: J) -> R<J> {
    s.call(tool, &v, &[], None)
}

#[test]
fn studio_rig_profiles_and_dry_run() -> R<()> {
    for (profile, joints) in [
        ("game_engine", 53),
        ("game_engine_with_breast", 55),
        ("default", 163),
        ("mixamo", 52),
        ("mixamo_unity", 64),
        ("cmu_mb", 31),
    ] {
        let mut s = Studio::default();
        let report = invoke(
            &mut s,
            "human_shape",
            json!({"controls":{"height_cm":176,"weight":0.15,"age":0.45}}),
        )?;
        assert!((val(&report["height"], 0.) - 1.76).abs() < 0.0001);
        let bound = invoke(&mut s, "human_rig", json!({"profile":profile}))?;
        assert_eq!(bound["joints"], joints);
        let result = invoke(&mut s, "human_weights", json!({"mode":"check"}))?;
        assert_eq!(result["invalid"], 0);
        let before = s.revision;
        let motion = invoke(
            &mut s,
            "human_retarget",
            json!({"clip":"walk","dry_run":true}),
        )?;
        assert!(num(&motion["matched"])? >= 22);
        assert_eq!(before, s.revision);
        let out = s.download()?;
        let (doc, _) = parse(&out)?;
        assert!(doc["animations"].as_array().is_none_or(Vec::is_empty));
    }
    Ok(())
}

#[test]
fn studio_transactional_brush_and_history() -> R<()> {
    let mut s = Studio::default();
    invoke(&mut s, "human", json!({"action":"open","asset":"model"}))?;
    let joint =
        invoke(&mut s, "human", json!({"action":"joints","limit":1}))?["items"][0]["joint"].clone();
    let before = s.download()?;
    let mark = json!({"mode":"set","vertices":[0,1],"value":0.213,"joint":joint});
    let result = invoke(
        &mut s,
        "human_weights",
        json!({"strokes":[mark,{"mode":"erase","joint":"__missing__","vertices":[0]}]}),
    );
    assert!(result.is_err());
    assert_eq!(before, s.download()?);
    invoke(&mut s, "human_weights", mark)?;
    let edited = s.download()?;
    assert_ne!(before, edited);
    invoke(&mut s, "human", json!({"action":"undo"}))?;
    assert_eq!(before, s.download()?);
    invoke(&mut s, "human", json!({"action":"redo"}))?;
    assert_eq!(edited, s.download()?);
    Ok(())
}

#[test]
fn studio_pose_and_capture() -> R<()> {
    let mut s = Studio::default();
    invoke(&mut s, "human_shape", json!({"controls":{}}))?;
    invoke(&mut s, "human_rig", json!({}))?;
    for (src, matched) in [
        ("walk", 53),
        ("pose-sys-benchmark", 52),
        ("capture-cheering", 22),
    ] {
        let r = invoke(
            &mut s,
            "human_retarget",
            json!({"clip":src,"root_motion":"in_place"}),
        )?;
        assert_eq!(r["matched"], matched);
    }
    let bytes = s.download()?;
    let (doc, _) = parse(&bytes)?;
    assert_eq!(arr(&doc, "animations")?.len(), 3);
    Ok(())
}
