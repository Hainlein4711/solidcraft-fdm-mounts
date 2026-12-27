//! FDM Mounts & Hardware for SolidCraft: hardware & mounting helpers for FDM 3D printing.
//!
//! Entries:
//! - `magnet-pocket`: round or rectangular pockets for press-fit/embedded neodymium magnets.
//! - `keyhole-slot`: stepped keyhole slots for wall-mounted screws (`M3`–`M6` or custom).
//! - `zip-tie-anchor`: raised 45° saddle bridges or recessed flush U-channels for cable ties.
//! - `mount-pattern`: Raspberry Pi, Arduino, 40–120 mm fans, NEMA 17, VESA 75/100 or custom grids.
//! - `dovetail-joint`: sliding dovetail sockets & pins with perpendicular flank clearance.
//! - `bearing-seat`: radial/linear bearing seats (`608`, `LM8UU`, etc.) & exact D-shaft bores.
//! - `panel-cutout`: connector, switch and display panel cutouts (`USB-C`, `D-sub`, `XLR`, `BNC`, pots, etc.).
//! - `clearance`: saves or resets the user's default fit clearance in user storage.
//! - `language`: chooses English or German for plugin messages.

mod bearing;
mod boss;
mod bottom;
mod clearance;
mod cutout;
mod dflat;
mod dovetail;
mod heat_set;
mod host;
mod i18n;
mod keyhole;
mod label;
mod magnet;
mod mount;
mod names;
mod nut;
mod pcb_clip;
mod slot;
mod ziptie;

#[cfg(target_arch = "wasm32")]
mod component {
    wit_bindgen::generate!({ path: "wit", world: "command-dialog-plugin" });

    use craft::plugin::types::{FieldFailure, PluginError};
    use craft::plugin::{commands, user_storage};
    use exports::craft::plugin::dialog_provider;
    use exports::craft::plugin::entry::Guest;
    use serde_json::{Value, json};

    use crate::bearing;
    use crate::boss;
    use crate::clearance;
    use crate::cutout;
    use crate::dflat;
    use crate::dovetail;
    use crate::heat_set::{self, PlanError};
    use crate::i18n::{self, Lang, t, tf};
    use crate::keyhole;
    use crate::label;
    use crate::magnet;
    use crate::mount;
    use crate::names::FeatureNames;
    use crate::nut;
    use crate::pcb_clip;
    use crate::slot;
    use crate::ziptie;
    use std::cell::RefCell;

    const CLEARANCE_KEY: &str = "clearance";
    const LANGUAGE_KEY: &str = "language";

    thread_local! {
        /// The feature names of this run's design, read on the first sketch the run creates.
        static NAMES: RefCell<Option<FeatureNames>> = const { RefCell::new(None) };
    }

    /// The error with its field's dialog title in the text.
    fn name_field(entry: &str, error: PluginError) -> PluginError {
        match error {
            PluginError::InvalidInput(FieldFailure { field, reason }) => {
                let reason = crate::host::explain(entry, &field, &reason);
                PluginError::InvalidInput(FieldFailure { field, reason })
            }
            other => other,
        }
    }

    /// Runs `sketch.create` under a name no other feature has yet (see `names.rs`), so a
    /// second pick or a second run does not fail with "another feature is called …".
    fn create_sketch(call: &Value) -> Result<String, PluginError> {
        let mut call = call.clone();
        if let Some(wanted) = call.get("name").and_then(Value::as_str).map(str::to_string) {
            let loaded = NAMES.with(|n| n.try_borrow().map(|s| s.is_some()).unwrap_or(false));
            if !loaded {
                let doc = parse(&commands::run("document.inspect", "{}")?)?;
                NAMES.with(|n| {
                    if let Ok(mut slot) = n.try_borrow_mut() {
                        *slot = Some(FeatureNames::from_document(&doc));
                    }
                });
            }
            let name = NAMES.with(|n| {
                n.try_borrow_mut()
                    .ok()
                    .and_then(|mut slot| slot.as_mut().map(|names| names.claim(&wanted)))
            });
            if let Some(name) = name {
                call["name"] = json!(name);
            }
        }
        commands::run("sketch.create", &call.to_string())
    }

    struct Plugin;

    impl Guest for Plugin {
        fn execute(entry: String, params: String) -> Result<String, PluginError> {
            NAMES.with(|n| {
                if let Ok(mut slot) = n.try_borrow_mut() {
                    *slot = None;
                }
            });
            use_stored_language();
            let params: Value =
                serde_json::from_str(&params).map_err(|e| invalid("params", e.to_string()))?;
            let result = match entry.as_str() {
                "magnet-pocket" => magnet_pocket(&params),
                "keyhole-slot" => keyhole_slot(&params),
                "zip-tie-anchor" => zip_tie_anchor(&params),
                "mount-pattern" => mount_pattern(&params),
                "dovetail-joint" => dovetail_joint(&params),
                "bearing-seat" => bearing_seat(&params),
                "panel-cutout" => panel_cutout(&params),
                "slotted-hole" => slotted_hole(&params),
                "pcb-snap-clip" => pcb_snap_clip(&params),
                "clearance" => set_clearance(&params),
                "language" => language(&params),
                _ => Err(invalid(
                    "entry",
                    tf("unknown entry `{0}`", &[&entry.as_str()]),
                )),
            };
            result.map_err(|e| name_field(&entry, e))
        }
    }

    impl dialog_provider::Guest for Plugin {
        fn update_fields(entry: String, values: String) -> Result<String, PluginError> {
            use_stored_language();
            let patch = match entry.as_str() {
                "panel-cutout" => {
                    cutout::dialog_patch(&serde_json::from_str(&values).unwrap_or(Value::Null))
                }
                "clearance" => clearance::dialog_patch(&stored_clearance()?),
                // Field names at the top level, as SolidCraft's dialog hooks expect.
                "language" => json!({
                    "language": {
                        "default": i18n::current().code()
                    }
                }),
                _ => json!({}),
            };
            Ok(patch.to_string())
        }
    }

    type FaceFrame = ([f64; 3], [f64; 3], [f64; 3]);

    fn flat_face_frame(
        body: &str,
        index: u64,
        field_name: &'static str,
    ) -> Result<FaceFrame, PluginError> {
        let faces = parse(&commands::run(
            "model.faces",
            &json!({ "body": body }).to_string(),
        )?)?;
        let n = label::face_normal(&faces, index)
            .ok_or_else(|| invalid(field_name, t("pick flat faces only")))?;
        let (x, y) =
            label::frame(n).ok_or_else(|| invalid(field_name, t("pick flat faces only")))?;
        Ok((n, x, y))
    }

    fn magnet_pocket(params: &Value) -> Result<String, PluginError> {
        let saved = clearance::active(&stored_clearance()?);
        let r = magnet::request(params, saved).map_err(from_plan)?;
        for pick in &r.picks {
            let (n, x, y) = flat_face_frame(&pick.body, pick.index, "faces")?;
            match r.shape {
                magnet::Shape::Round { diameter } => match r.mode {
                    magnet::Mode::Open => {
                        commands::run(
                            "solid.hole",
                            &magnet::round_open_hole_call(&r, pick, diameter).to_string(),
                        )?;
                    }
                    magnet::Mode::Embedded => {
                        commands::run(
                            "solid.cylinder",
                            &magnet::round_embedded_cut_call(&r, pick, n, diameter).to_string(),
                        )?;
                    }
                },
                magnet::Shape::Rect { width, length } => {
                    let (u, v) = nut::rotated_frame(x, y, r.angle);
                    let sketch = parse(&create_sketch(&magnet::rect_sketch_call(
                        &r, pick, n, u, v,
                    ))?)?;
                    let id = sketch.get("sketch").cloned().unwrap_or(Value::Null);
                    commands::run(
                        "sketch.line",
                        &magnet::rect_line_call(&r, width, length, &id).to_string(),
                    )?;
                    commands::run("sketch.finish", "{}")?;
                    commands::run(
                        "solid.extrude",
                        &magnet::rect_extrude_call(&r, &pick.body, &id).to_string(),
                    )?;
                }
            }
            if let Some(vent) = magnet::vent_hole_call(&r, pick) {
                commands::run("solid.hole", &vent.to_string())?;
            }
        }
        Ok(magnet::reply(&r).to_string())
    }

    fn keyhole_slot(params: &Value) -> Result<String, PluginError> {
        let saved = clearance::active(&stored_clearance()?);
        let r = keyhole::request(params, saved).map_err(from_plan)?;
        let (r_head, r_shank) = (r.eff_head_d() / 2.0, r.eff_shank_d() / 2.0);
        for (i, pick) in r.picks.iter().enumerate() {
            let (n, x, y) = flat_face_frame(&pick.body, pick.index, "faces")?;
            let (u, v) = nut::rotated_frame(x, y, r.angle);
            commands::run(
                "solid.cylinder",
                &keyhole::entry_cylinder_call(&r, pick, n).to_string(),
            )?;

            let mut sk_front_call = keyhole::slot_sketch_call(pick, n, u, v, 0.0);
            sk_front_call["name"] = json!(format!("Keyhole front {}", i + 1));
            let sk_front = parse(&create_sketch(&sk_front_call)?)?;
            let id_front = sk_front.get("sketch").cloned().unwrap_or(Value::Null);
            commands::run(
                "sketch.line",
                &keyhole::slot_line_call(r.slot_length, r_shank, &id_front).to_string(),
            )?;
            commands::run("sketch.finish", "{}")?;
            commands::run(
                "solid.extrude",
                &keyhole::slot_extrude_call(&pick.body, r.front_wall + 0.2, &id_front).to_string(),
            )?;
            commands::run(
                "solid.cylinder",
                &keyhole::end_cylinder_call(
                    pick,
                    n,
                    u,
                    r.slot_length,
                    -0.1,
                    r.eff_shank_d(),
                    r.front_wall + 0.3,
                )
                .to_string(),
            )?;

            let mut sk_rear_call = keyhole::slot_sketch_call(pick, n, u, v, r.front_wall);
            sk_rear_call["name"] = json!(format!("Keyhole rear {}", i + 1));
            let sk_rear = parse(&create_sketch(&sk_rear_call)?)?;
            let id_rear = sk_rear.get("sketch").cloned().unwrap_or(Value::Null);
            commands::run(
                "sketch.line",
                &keyhole::slot_line_call(r.slot_length, r_head, &id_rear).to_string(),
            )?;
            commands::run("sketch.finish", "{}")?;
            commands::run(
                "solid.extrude",
                &keyhole::slot_extrude_call(&pick.body, r.rear_depth(), &id_rear).to_string(),
            )?;
            commands::run(
                "solid.cylinder",
                &keyhole::end_cylinder_call(
                    pick,
                    n,
                    u,
                    r.slot_length,
                    r.front_wall,
                    r.eff_head_d(),
                    r.rear_depth(),
                )
                .to_string(),
            )?;
        }
        Ok(keyhole::reply(&r).to_string())
    }

    fn zip_tie_anchor(params: &Value) -> Result<String, PluginError> {
        let saved = clearance::active(&stored_clearance()?);
        let r = ziptie::request(params, saved).map_err(from_plan)?;
        for (i, pick) in r.picks.iter().enumerate() {
            let (n, x, y) = flat_face_frame(&pick.body, pick.index, "faces")?;
            let (u, v) = nut::rotated_frame(x, y, r.angle);
            match r.mode {
                ziptie::Mode::Raised => {
                    let half = r.bridge_length / 2.0;
                    let mut sk1_call = ziptie::raised_sketch_call(pick, n, u, v, -half);
                    sk1_call["name"] = json!(format!("Zip-tie bridge {}", i + 1));
                    let sk1 = parse(&create_sketch(&sk1_call)?)?;
                    let id1 = sk1.get("sketch").cloned().unwrap_or(Value::Null);
                    commands::run(
                        "sketch.line",
                        &ziptie::raised_outer_line_call(&r, &id1).to_string(),
                    )?;
                    commands::run("sketch.finish", "{}")?;
                    commands::run(
                        "solid.extrude",
                        &ziptie::raised_extrude_call(&pick.body, r.bridge_length, "join", &id1)
                            .to_string(),
                    )?;

                    let mut sk2_call = ziptie::raised_sketch_call(pick, n, u, v, -(half + 0.2));
                    sk2_call["name"] = json!(format!("Zip-tie slot {}", i + 1));
                    let sk2 = parse(&create_sketch(&sk2_call)?)?;
                    let id2 = sk2.get("sketch").cloned().unwrap_or(Value::Null);
                    commands::run(
                        "sketch.line",
                        &ziptie::raised_inner_line_call(&r, &id2).to_string(),
                    )?;
                    commands::run("sketch.finish", "{}")?;
                    commands::run(
                        "solid.extrude",
                        &ziptie::raised_extrude_call(
                            &pick.body,
                            r.bridge_length + 0.4,
                            "cut",
                            &id2,
                        )
                        .to_string(),
                    )?;
                }
                ziptie::Mode::Recessed => {
                    for (j, (offset, pts, depth)) in
                        ziptie::recessed_cuts(&r).into_iter().enumerate()
                    {
                        let mut sk_call = ziptie::recessed_sketch_call(pick, n, u, v, offset);
                        sk_call["name"] = json!(format!("Zip-tie channel {}-{}", i + 1, j + 1));
                        let sk = parse(&create_sketch(&sk_call)?)?;
                        let id = sk.get("sketch").cloned().unwrap_or(Value::Null);
                        commands::run(
                            "sketch.line",
                            &json!({ "points": pts, "closed": true, "sketch": id }).to_string(),
                        )?;
                        commands::run("sketch.finish", "{}")?;
                        commands::run(
                            "solid.extrude",
                            &json!({
                                "sketch": id,
                                "distance": depth,
                                "direction": "negative",
                                "operation": "cut",
                                "targets": [&pick.body],
                            })
                            .to_string(),
                        )?;
                    }
                }
            }
        }
        Ok(ziptie::reply(&r).to_string())
    }

    fn mount_pattern(params: &Value) -> Result<String, PluginError> {
        let r = mount::request(params).map_err(from_plan)?;
        let stored_sizes = json!({});
        let (n, x, y) = flat_face_frame(&r.body, r.index, "face")?;
        let (u, v) = nut::rotated_frame(x, y, r.angle);
        let hole_d = mount::hole_diameter(&r, &stored_sizes);

        for off in &r.offsets {
            let pt = mount::world_point(r.point, u, v, *off);
            match r.style {
                mount::Style::ClearanceHole => {
                    commands::run(
                        "solid.hole",
                        &json!({
                            "position": pt,
                            "diameter": hole_d,
                            "depth": r.hole_depth,
                            "targets": [&r.body],
                        })
                        .to_string(),
                    )?;
                }
                mount::Style::HeatSetHole => {
                    let defaults = heat_set::defaults(&r.size, &stored_sizes);
                    let mut call = json!({
                        "position": pt,
                        "diameter": hole_d,
                        "depth": r.insert_length + defaults.reserve,
                        "targets": [&r.body],
                    });
                    if defaults.chamfer > 0.0 {
                        call["type"] = json!("countersink");
                        call["cs_diameter"] = json!(hole_d + 2.0 * defaults.chamfer);
                        call["cs_angle"] = json!(90.0);
                    }
                    commands::run("solid.hole", &call.to_string())?;
                }
                mount::Style::InsertBoss => {
                    let boss_req = boss::Request {
                        picks: vec![],
                        size: r.size.clone(),
                        hole_diameter: hole_d,
                        hole_depth: (r.insert_length + 0.8).min(r.boss_height),
                        chamfer: 0.4,
                        wall_thickness: r.wall_thickness,
                        boss_diameter: hole_d + 2.0 * r.wall_thickness,
                        boss_height: r.boss_height,
                        base_chamfer: r.base_chamfer,
                    };
                    let pick = boss::Pick {
                        body: r.body.clone(),
                        index: r.index,
                        point: pt,
                    };
                    commands::run(
                        "solid.cylinder",
                        &boss::cylinder_call(&boss_req, &pick, n).to_string(),
                    )?;
                    if let Some(cone) = boss::cone_call(&boss_req, &pick, n) {
                        commands::run("solid.cone", &cone.to_string())?;
                    }
                    commands::run(
                        "solid.hole",
                        &boss::hole_call(&boss_req, &pick, n).to_string(),
                    )?;
                }
            }
        }
        if let Some(cut) = mount::center_cutout_call(&r, n) {
            commands::run("solid.cylinder", &cut.to_string())?;
        }
        Ok(mount::reply(&r, hole_d).to_string())
    }

    fn dovetail_joint(params: &Value) -> Result<String, PluginError> {
        let saved = clearance::active(&stored_clearance()?);
        let r = dovetail::request(params, saved).map_err(from_plan)?;
        for pick in &r.picks {
            let (n, x, y) = flat_face_frame(&pick.body, pick.index, "faces")?;
            let (u, v) = nut::rotated_frame(x, y, r.angle);
            let sk = parse(&create_sketch(&dovetail::sketch_call(&r, pick, u, v, n))?)?;
            let id = sk.get("sketch").cloned().unwrap_or(Value::Null);
            commands::run("sketch.line", &dovetail::line_call(&r, &id).to_string())?;
            commands::run("sketch.finish", "{}")?;
            commands::run(
                "solid.extrude",
                &dovetail::extrude_call(&r, &pick.body, &id).to_string(),
            )?;
        }
        Ok(dovetail::reply(&r).to_string())
    }

    fn bearing_seat(params: &Value) -> Result<String, PluginError> {
        let saved = clearance::active(&stored_clearance()?);
        let r = bearing::request(params, saved).map_err(from_plan)?;
        for pick in &r.picks {
            let (n, x, y) = flat_face_frame(&pick.body, pick.index, "faces")?;
            if let Some(hole) = bearing::bearing_seat_hole_call(&r, pick) {
                commands::run("solid.hole", &hole.to_string())?;
                if let Some(rel) = bearing::bearing_relief_cut_call(&r, pick, n) {
                    commands::run("solid.cylinder", &rel.to_string())?;
                }
            } else if let bearing::Kind::DShaft { angle, .. } = r.kind {
                let (u, v) = nut::rotated_frame(x, y, angle);
                if let Some(cyl) =
                    bearing::dshaft_tool_cylinder_call(&r, pick, n, "FDM D-shaft tool")
                {
                    let rep = commands::run("solid.cylinder", &cyl.to_string())?;
                    let tool = created(&rep, "FDM D-shaft tool");
                    let sk = parse(&create_sketch(&bearing::dshaft_flat_sketch_call(
                        pick, n, u, v,
                    ))?)?;
                    let id = sk.get("sketch").cloned().unwrap_or(Value::Null);
                    if let Some(line) = bearing::dshaft_flat_line_call(&r, &id) {
                        commands::run("sketch.line", &line.to_string())?;
                    }
                    commands::run("sketch.finish", "{}")?;
                    if let Some(ext) = bearing::dshaft_flat_extrude_call(&r, &tool, &id) {
                        commands::run("solid.extrude", &ext.to_string())?;
                    }
                    commands::run(
                        "solid.combine",
                        &bearing::dshaft_combine_cut_call(&pick.body, &tool).to_string(),
                    )?;
                }
            }
        }
        Ok(bearing::reply(&r).to_string())
    }

    fn panel_cutout(params: &Value) -> Result<String, PluginError> {
        let saved = clearance::active(&stored_clearance()?);
        let r = cutout::request(params, saved).map_err(from_plan)?;
        for pick in &r.picks {
            let (n, x, y) = flat_face_frame(&pick.body, pick.index, "faces")?;
            let (u, v) = nut::rotated_frame(x, y, r.angle);
            if let cutout::Shape::Round { diameter } = r.shape {
                commands::run(
                    "solid.cylinder",
                    &cutout::round_cut_call(pick, n, diameter + 2.0 * r.clearance, r.depth)
                        .to_string(),
                )?;
            } else if let Some(hole) = cutout::d_hole(&r) {
                d_flat_cut(pick, n, u, v, hole, r.depth)?;
            } else if let Some(points) = cutout::outline(&r) {
                let sk = parse(&create_sketch(&cutout::sketch_call(&r.preset, pick, u, v))?)?;
                let id = sk.get("sketch").cloned().unwrap_or(Value::Null);
                commands::run(
                    "sketch.line",
                    &cutout::poly_line_call(points, &id).to_string(),
                )?;
                commands::run("sketch.finish", "{}")?;
                commands::run(
                    "solid.extrude",
                    &cutout::extrude_call(&pick.body, r.depth, &id).to_string(),
                )?;
                if let cutout::Shape::Stadium { width, height } = r.shape {
                    for end in cutout::stadium_end_cuts(&r, pick, n, u, width, height) {
                        commands::run("solid.cylinder", &end.to_string())?;
                    }
                }
            }
            for hole in cutout::mounting_hole_calls(&r, pick, u, v) {
                commands::run("solid.hole", &hole.to_string())?;
            }
        }
        Ok(cutout::reply(&r).to_string())
    }

    /// Cuts a D-shaped hole: a tool cylinder, minus the part beyond the flat, cut from the part.
    fn d_flat_cut(
        pick: &nut::Pick,
        n: [f64; 3],
        u: [f64; 3],
        v: [f64; 3],
        hole: dflat::DHole,
        depth: f64,
    ) -> Result<(), PluginError> {
        let rep = commands::run(
            "solid.cylinder",
            &dflat::tool_cylinder_call(pick, n, hole, depth, "FDM D-hole tool").to_string(),
        )?;
        let tool = created(&rep, "FDM D-hole tool");
        let sk = parse(&create_sketch(&dflat::flat_sketch_call(
            pick,
            n,
            u,
            v,
            &nut::pick_name("D-hole flat", pick),
        ))?)?;
        let id = sk.get("sketch").cloned().unwrap_or(Value::Null);
        commands::run("sketch.line", &dflat::flat_line_call(hole, &id).to_string())?;
        commands::run("sketch.finish", "{}")?;
        commands::run(
            "solid.extrude",
            &dflat::flat_extrude_call(&tool, depth, &id).to_string(),
        )?;
        commands::run(
            "solid.combine",
            &dflat::combine_cut_call(&pick.body, &tool).to_string(),
        )?;
        Ok(())
    }

    fn slotted_hole(params: &Value) -> Result<String, PluginError> {
        let saved = clearance::active(&stored_clearance()?);
        let r = slot::request(params, saved).map_err(from_plan)?;
        for pick in &r.picks {
            let (n, x, y) = flat_face_frame(&pick.body, pick.index, "faces")?;
            let (u, v) = slot::rotate_frame(x, y, r.angle);
            for call in slot::end_cylinder_calls(pick, n, u, r.slot_length, r.eff_width(), r.depth)
            {
                commands::run("solid.cylinder", &call.to_string())?;
            }
            let sketch = parse(&create_sketch(&slot::bridge_sketch_call(pick, u, v))?)?;
            let id = sketch.get("sketch").cloned().unwrap_or(Value::Null);
            commands::run(
                "sketch.line",
                &slot::bridge_line_call(r.slot_length, r.eff_width(), &id).to_string(),
            )?;
            commands::run("sketch.finish", "{}")?;
            commands::run(
                "solid.extrude",
                &slot::bridge_extrude_call(&pick.body, r.depth, &id).to_string(),
            )?;
            if r.counterbore {
                for call in slot::end_cylinder_calls(
                    pick,
                    n,
                    u,
                    r.slot_length,
                    r.eff_head_width(),
                    r.head_depth,
                ) {
                    commands::run("solid.cylinder", &call.to_string())?;
                }
                let csk_sk = parse(&create_sketch(&slot::bridge_sketch_call(pick, u, v))?)?;
                let csk_id = csk_sk.get("sketch").cloned().unwrap_or(Value::Null);
                commands::run(
                    "sketch.line",
                    &slot::bridge_line_call(r.slot_length, r.eff_head_width(), &csk_id).to_string(),
                )?;
                commands::run("sketch.finish", "{}")?;
                commands::run(
                    "solid.extrude",
                    &slot::bridge_extrude_call(&pick.body, r.head_depth, &csk_id).to_string(),
                )?;
            }
        }
        Ok(slot::reply(&r).to_string())
    }

    fn pcb_snap_clip(params: &Value) -> Result<String, PluginError> {
        let saved = clearance::active(&stored_clearance()?);
        let r = pcb_clip::request(params, saved).map_err(from_plan)?;
        for pick in &r.picks {
            let (n, x, y) = flat_face_frame(&pick.body, pick.index, "faces")?;
            let (u, v) = pcb_clip::rotate_frame(x, y, r.angle);
            let sketch = parse(&create_sketch(&pcb_clip::clip_sketch_call(
                &r, pick, n, u, v,
            ))?)?;
            let id = sketch.get("sketch").cloned().unwrap_or(Value::Null);
            commands::run(
                "sketch.line",
                &pcb_clip::clip_line_call(&r, &id).to_string(),
            )?;
            commands::run("sketch.finish", "{}")?;
            commands::run(
                "solid.extrude",
                &pcb_clip::clip_extrude_call(&r, &pick.body, &id).to_string(),
            )?;
        }
        Ok(pcb_clip::reply(&r).to_string())
    }

    fn set_clearance(params: &Value) -> Result<String, PluginError> {
        let (next, reply) = clearance::save(params).map_err(from_plan)?;
        match next {
            Some(v) => user_storage::set(CLEARANCE_KEY, &v.to_string())?,
            None => {
                let _ = user_storage::remove(CLEARANCE_KEY)?;
            }
        }
        Ok(reply.to_string())
    }

    fn stored_clearance() -> Result<Value, PluginError> {
        match user_storage::get(CLEARANCE_KEY)? {
            None => Ok(Value::Null),
            Some(text) => Ok(serde_json::from_str(&text).unwrap_or(Value::Null)),
        }
    }

    fn use_stored_language() {
        let stored = user_storage::get(LANGUAGE_KEY).ok().flatten();
        i18n::set(i18n::from_stored(stored.as_deref()));
    }

    fn language(params: &Value) -> Result<String, PluginError> {
        let lang = match params.get("language") {
            None | Some(Value::Null) => Lang::En,
            Some(v) => v
                .as_str()
                .and_then(Lang::from_code)
                .ok_or_else(|| invalid("language", t("must be `en` or `de`")))?,
        };
        user_storage::set(LANGUAGE_KEY, &json!(lang.code()).to_string())?;
        Ok(json!({ "language": lang.code() }).to_string())
    }

    fn created(reply: &str, fallback: &str) -> String {
        serde_json::from_str::<Value>(reply)
            .ok()
            .and_then(|v| {
                v.get("created_bodies")?
                    .get(0)?
                    .as_str()
                    .map(str::to_string)
            })
            .unwrap_or_else(|| fallback.to_string())
    }

    fn parse(text: &str) -> Result<Value, PluginError> {
        serde_json::from_str(text).map_err(|e| invalid("reply", e.to_string()))
    }

    fn from_plan(e: PlanError) -> PluginError {
        match e {
            PlanError::Field { field, reason } => invalid(field, reason),
        }
    }

    fn invalid(field: &str, reason: impl Into<String>) -> PluginError {
        PluginError::InvalidInput(FieldFailure {
            field: field.into(),
            reason: t(&reason.into()),
        })
    }

    export!(Plugin);
}
