//! Conformité à `ENGINE-CONFORMANCE-v1`, le jeu de vecteurs exporté par le
//! moteur TypeScript d'in.gnu6 (`scripts/engine-conformance.ts`).
//!
//! Chaque section rejoue les entrées enregistrées avec cette crate et compare
//! les sorties aux attentes du moteur de référence. Les nombres sont comparés
//! avec la tolérance déclarée par le jeu ; les chaînes, booléens et structures
//! exactement.

use in_gnu6_core::{
    AnalyticSpring, DEFAULT_SETTLE_THRESHOLDS, EntityId, SceneEngine, SceneEngineError,
    SceneMutation, SceneState, SettleThresholds, Shape2, SpringConfig, SpringState, Vec2, add,
    assert_acyclic_hierarchy, assert_scene_laws, canonical, clamp, compose_pose,
    diff_scene_lifecycle, distance, inspect_scene_laws, integrate_scalar, magnitude, mul,
    propagator, spring_acceleration, spring_settled, spring_step, spring_step_ramp, sub,
    valid_pose, valid_spring, world_pose,
};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

const CONFORMANCE: &str = include_str!("fixtures/engine-conformance.v1.json");

fn doc() -> Value {
    serde_json::from_str(CONFORMANCE).expect("the conformance fixture is JSON")
}

fn read<T: DeserializeOwned>(value: &Value) -> T {
    serde_json::from_value(value.clone())
        .unwrap_or_else(|error| panic!("cannot read {value} as the crate's type: {error}"))
}

fn value<T: serde::Serialize>(item: &T) -> Value {
    serde_json::to_value(item).expect("the crate's types serialize")
}

/// Compare deux valeurs JSON : nombres à la tolérance près (relative, plancher
/// à 1), le reste exactement.
fn close(actual: &Value, expected: &Value, tolerance: f64, path: &str) -> Result<(), String> {
    match (actual, expected) {
        (Value::Number(a), Value::Number(b)) => {
            let (a, b) = (
                a.as_f64()
                    .ok_or_else(|| format!("{path}: number out of f64"))?,
                b.as_f64()
                    .ok_or_else(|| format!("{path}: number out of f64"))?,
            );
            let scale = 1.0_f64.max(a.abs()).max(b.abs());
            if (a - b).abs() <= tolerance * scale + 1e-12 {
                Ok(())
            } else {
                Err(format!("{path}: {a} ≠ {b} (tolerance {tolerance})"))
            }
        }
        (Value::Array(a), Value::Array(b)) => {
            if a.len() != b.len() {
                return Err(format!(
                    "{path}: array of {} where {} expected",
                    a.len(),
                    b.len()
                ));
            }
            for (index, (item, want)) in a.iter().zip(b).enumerate() {
                close(item, want, tolerance, &format!("{path}[{index}]"))?;
            }
            Ok(())
        }
        (Value::Object(a), Value::Object(b)) => {
            if a.len() != b.len() || !b.keys().all(|key| a.contains_key(key)) {
                return Err(format!("{path}: object keys differ ({a:?} vs {b:?})"));
            }
            for (key, want) in b {
                let item = a
                    .get(key)
                    .ok_or_else(|| format!("{path}: missing key {key}"))?;
                close(item, want, tolerance, &format!("{path}.{key}"))?;
            }
            Ok(())
        }
        _ if actual == expected => Ok(()),
        _ => Err(format!("{path}: {actual} ≠ {expected}")),
    }
}

fn assert_close(actual: &Value, expected: &Value, tolerance: f64, path: &str) {
    if let Err(message) = close(actual, expected, tolerance, path) {
        panic!("{message}");
    }
}

fn tolerance(doc: &Value) -> f64 {
    doc["tolerance"]["numbers"]
        .as_f64()
        .expect("the fixture names its numeric tolerance")
}

#[test]
fn the_contract_names_its_cross_language_tolerance() {
    let doc = doc();
    assert_eq!(doc["contract"], "ENGINE-CONFORMANCE-v1");
    let cross = doc["tolerance"]["crossLanguage"]
        .as_f64()
        .expect("crossLanguage tolerance");
    assert!(
        cross <= 1e-6,
        "a cross-language tolerance above 1e-6 is too loose"
    );
    assert!(
        doc["laws"]
            .as_array()
            .is_some_and(|cases| cases.len() >= 12)
    );
    assert!(
        doc["engine"]["cases"]
            .as_array()
            .is_some_and(|cases| cases.len() >= 3)
    );
}

#[test]
fn the_scene_laws_report_violations_in_order_and_refuse_the_same_states() {
    let doc = doc();
    let tolerance = tolerance(&doc);
    for case in doc["laws"].as_array().expect("laws cases") {
        let name = case["name"].as_str().expect("case name");
        let state: SceneState = read(&case["state"]);
        let violations = inspect_scene_laws(&state);
        assert_close(
            &value(&violations),
            &case["violations"],
            tolerance,
            &format!("laws/{name}/violations"),
        );
        let expected = case["assertMessage"].as_str();
        match (assert_scene_laws(&state), expected) {
            (Ok(()), None) => {}
            (Err(error), Some(message)) => {
                assert_eq!(error.to_string(), message, "laws/{name}/assertMessage");
            }
            (result, expected) => {
                panic!("laws/{name}: assert_scene_laws gave {result:?}, expected {expected:?}");
            }
        }
    }
}

#[test]
fn the_scalar_dynamics_reproduce_the_vectors() {
    let doc = doc();
    let tolerance = tolerance(&doc);
    for case in doc["math"]["vec2"].as_array().expect("vec2 cases") {
        let a: Vec2 = read(&case["a"]);
        let b: Vec2 = read(&case["b"]);
        let scalar = case["scalar"].as_f64().expect("scalar");
        let expected = &case["expected"];
        assert_close(&value(&add(a, b)), &expected["add"], tolerance, "vec2/add");
        assert_close(&value(&sub(a, b)), &expected["sub"], tolerance, "vec2/sub");
        assert_close(
            &value(&mul(a, scalar)),
            &expected["mul"],
            tolerance,
            "vec2/mul",
        );
        assert_close(
            &json!(magnitude(a)),
            &expected["magnitude"],
            tolerance,
            "vec2/magnitude",
        );
        assert_close(
            &json!(distance(a, b)),
            &expected["distance"],
            tolerance,
            "vec2/distance",
        );
    }
    for case in doc["math"]["clamp"].as_array().expect("clamp cases") {
        let got = clamp(
            case["value"].as_f64().expect("value"),
            case["min"].as_f64().expect("min"),
            case["max"].as_f64().expect("max"),
        );
        assert_close(&json!(got), &case["expected"], tolerance, "math/clamp");
    }
    for case in doc["math"]["validPose"].as_array().expect("pose cases") {
        let pose = read(&case["pose"]);
        assert_eq!(
            json!(valid_pose(&pose)),
            case["expected"],
            "math/validPose {pose:?}"
        );
    }
    for case in doc["math"]["springAcceleration"]
        .as_array()
        .expect("acceleration cases")
    {
        let config: SpringConfig = read(&case["config"]);
        let got = spring_acceleration(
            case["position"].as_f64().expect("position"),
            case["velocity"].as_f64().expect("velocity"),
            case["target"].as_f64().expect("target"),
            config.stiffness,
            config.damping,
            config.mass,
        );
        assert_close(
            &json!(got),
            &case["expected"],
            tolerance,
            "math/springAcceleration",
        );
    }
    for case in doc["math"]["integrateScalar"]
        .as_array()
        .expect("integration cases")
    {
        let config: SpringConfig = read(&case["config"]);
        let (position, velocity) = integrate_scalar(
            case["position"].as_f64().expect("position"),
            case["velocity"].as_f64().expect("velocity"),
            case["target"].as_f64().expect("target"),
            case["dt"].as_f64().expect("dt"),
            config.stiffness,
            config.damping,
            config.mass,
        );
        let got = value(&SpringState { position, velocity });
        assert_close(&got, &case["expected"], tolerance, "math/integrateScalar");
    }
}

#[test]
fn the_analytic_spring_reproduces_its_three_regimes() {
    let doc = doc();
    let tolerance = tolerance(&doc);
    let spring = &doc["spring"];

    for case in spring["canonical"].as_array().expect("canonical cases") {
        let config: SpringConfig = read(&case["config"]);
        let got = canonical(&config);
        assert_close(
            &json!(got),
            &case["expected"],
            tolerance,
            "spring/canonical",
        );
    }
    for case in spring["valid"].as_array().expect("valid cases") {
        let config: SpringConfig = read(&case["config"]);
        assert_eq!(
            valid_spring(&config),
            case["expected"].as_bool().expect("expected")
        );
    }
    for case in spring["propagator"].as_array().expect("propagator cases") {
        let config: SpringConfig = read(&case["config"]);
        let dt = case["dt"].as_f64().expect("dt");
        let got = propagator(&config, dt);
        assert_close(
            &value(&got),
            &case["expected"],
            tolerance,
            "spring/propagator",
        );
    }
    for case in spring["step"].as_array().expect("step cases") {
        let config: SpringConfig = read(&case["config"]);
        let state: SpringState = read(&case["state"]);
        let got = spring_step(
            &config,
            &state,
            case["target"].as_f64().expect("target"),
            case["dt"].as_f64().expect("dt"),
        );
        assert_close(&value(&got), &case["expected"], tolerance, "spring/step");
    }
    for case in spring["ramp"].as_array().expect("ramp cases") {
        let config: SpringConfig = read(&case["config"]);
        let state: SpringState = read(&case["state"]);
        let got = spring_step_ramp(
            &config,
            &state,
            case["target"].as_f64().expect("target"),
            case["targetVelocity"].as_f64().expect("targetVelocity"),
            case["dt"].as_f64().expect("dt"),
        );
        assert_close(&value(&got), &case["expected"], tolerance, "spring/ramp");
    }
    for case in spring["settled"].as_array().expect("settled cases") {
        let config: SpringConfig = read(&case["config"]);
        let state: SpringState = read(&case["state"]);
        let epsilon = case
            .get("epsilon")
            .and_then(Value::as_f64)
            .unwrap_or(in_gnu6_core::SPRING_EPSILON);
        let got = spring_settled(
            &config,
            &state,
            case["target"].as_f64().expect("target"),
            epsilon,
        );
        assert_eq!(
            got,
            case["expected"].as_bool().expect("expected"),
            "spring/settled"
        );
    }
    for case in spring["analytic"].as_array().expect("analytic cases") {
        let name = case["name"].as_str().expect("case name");
        let config: SpringConfig = read(&case["config"]);
        let mut analytic = AnalyticSpring::with_state(
            config,
            case["value"].as_f64().expect("value"),
            case["epsilon"].as_f64().expect("epsilon"),
        )
        .expect("a valid spring");
        for op in case["ops"].as_array().expect("ops") {
            match op["op"].as_str().expect("op kind") {
                "aim" => {
                    analytic.aim(op["target"].as_f64().expect("target"));
                }
                "snap" => {
                    analytic.snap(op["value"].as_f64().expect("value"));
                }
                "advance" => {
                    analytic.advance(
                        op["dt"].as_f64().expect("dt"),
                        op["reduced"].as_bool().expect("reduced"),
                    );
                }
                other => panic!("spring/analytic/{name}: unknown op {other}"),
            }
        }
        let got = json!({
            "value": analytic.value(),
            "velocity": analytic.velocity(),
            "settled": analytic.settled(),
        });
        assert_close(
            &got,
            &case["final"],
            tolerance,
            &format!("spring/analytic/{name}"),
        );
    }

    let invalid: SpringConfig = read(&spring["invalidConfig"]["config"]);
    let error = AnalyticSpring::new(invalid).expect_err("an invalid spring is refused");
    assert_eq!(
        error.to_string(),
        spring["invalidConfig"]["error"]
            .as_str()
            .expect("error message")
    );
}

fn run_op(engine: &mut SceneEngine, op: &Value) -> Result<Option<bool>, SceneEngineError> {
    match op["op"].as_str().expect("op kind") {
        "snapshot" => Ok(None),
        "mutate" => engine
            .mutate(read::<SceneMutation>(&op["change"]))
            .map(|_| None),
        "setTarget" => engine.set_target(read(&op["target"])).map(|_| None),
        "clearTarget" => engine
            .clear_target(&read::<EntityId>(&op["id"]))
            .map(|_| None),
        "setShape" => {
            let id: EntityId = read(&op["id"]);
            let shape: Shape2 = read(&op["shape"]);
            engine.set_shape(&id, shape).map(|_| None)
        }
        "settleTarget" => engine
            .settle_target(&read::<EntityId>(&op["id"]))
            .map(|_| None),
        "step" => engine.step(op["dt"].as_f64().expect("dt")).map(|_| None),
        "isTargetSettled" => {
            let id: EntityId = read(&op["id"]);
            let thresholds: SettleThresholds = match op.get("thresholds") {
                Some(t) => read(t),
                None => DEFAULT_SETTLE_THRESHOLDS,
            };
            Ok(Some(engine.is_target_settled(&id, &thresholds)))
        }
        other => panic!("unknown engine op {other}"),
    }
}

#[test]
fn the_scene_engine_reproduces_each_transaction_and_refusal() {
    let doc = doc();
    let tolerance = tolerance(&doc);
    for case in doc["engine"]["cases"].as_array().expect("engine cases") {
        let name = case["name"].as_str().expect("case name");
        let ops = case["ops"].as_array().expect("ops");
        let results = case["results"].as_array().expect("results");
        assert_eq!(ops.len(), results.len(), "engine/{name}: one result per op");

        let mut engine = SceneEngine::new();
        for (index, (op, recorded)) in ops.iter().zip(results).enumerate() {
            let path = format!("engine/{name}/{index}/{}", op["op"].as_str().unwrap_or("?"));
            let outcome = run_op(&mut engine, op);
            let expected_error = recorded["error"].as_str();
            match (outcome, expected_error) {
                (Ok(result), None) => {
                    if let Some(state) = recorded.get("state").filter(|state| !state.is_null()) {
                        assert_close(&value(engine.snapshot()), state, tolerance, &path);
                    }
                    if let Some(expected) = recorded.get("result").and_then(Value::as_bool) {
                        assert_eq!(result, Some(expected), "{path}");
                    }
                }
                (Err(error), Some(message)) => {
                    assert_eq!(error.to_string(), message, "{path}");
                }
                (Ok(_), Some(message)) => {
                    panic!("{path}: the op succeeded where « {message} » was expected");
                }
                (Err(error), None) => panic!("{path}: the op failed: {error}"),
            }
        }
    }

    let invalid: SceneState = read(&doc["engine"]["invalidInitial"]["state"]);
    let error = SceneEngine::from_state(invalid).expect_err("an invalid initial state is refused");
    assert_eq!(
        error.to_string(),
        doc["engine"]["invalidInitial"]["error"]
            .as_str()
            .expect("initial error")
    );
}

#[test]
fn the_hierarchy_composes_and_refuses_cycles() {
    let doc = doc();
    let tolerance = tolerance(&doc);

    for case in doc["hierarchy"]["compose"]
        .as_array()
        .expect("compose cases")
    {
        let parent = read(&case["parent"]);
        let child = read(&case["child"]);
        let got = compose_pose(&parent, &child);
        assert_close(
            &value(&got),
            &case["expected"],
            tolerance,
            "hierarchy/compose",
        );
    }

    for case in doc["hierarchy"]["world"].as_array().expect("world cases") {
        let name = case["name"].as_str().expect("case name");
        let state: SceneState = read(&case["state"]);
        let id: EntityId = read(&case["id"]);
        let expected_error = case["error"].as_str();
        match (world_pose(&state, &id), expected_error) {
            (Ok(pose), None) => {
                let got = value(&pose);
                assert_close(
                    &got,
                    &case["expected"],
                    tolerance,
                    &format!("hierarchy/world/{name}"),
                );
            }
            (Err(error), Some(message)) => assert_eq!(error.to_string(), message, "{name}"),
            (result, expected) => {
                panic!("hierarchy/world/{name}: gave {result:?}, expected {expected:?}");
            }
        }
    }

    for case in doc["hierarchy"]["acyclic"]
        .as_array()
        .expect("acyclic cases")
    {
        let name = case["name"].as_str().expect("case name");
        let state: SceneState = read(&case["state"]);
        let expected_error = case["error"].as_str();
        match (assert_acyclic_hierarchy(&state), expected_error) {
            (Ok(()), None) => {}
            (Err(error), Some(message)) => assert_eq!(error.to_string(), message, "{name}"),
            (result, expected) => {
                panic!("hierarchy/acyclic/{name}: gave {result:?}, expected {expected:?}");
            }
        }
    }
}

#[test]
fn the_lifecycle_delta_is_set_arithmetic_over_identity() {
    let doc = doc();
    let tolerance = tolerance(&doc);
    let cases = doc["lifecycle"]["cases"]
        .as_array()
        .expect("lifecycle cases");
    for case in cases {
        let name = case["name"].as_str().expect("case name");
        let before: SceneState = read(&case["before"]);
        let after: SceneState = read(&case["after"]);
        let got = diff_scene_lifecycle(&before, &after).expect("valid scenes have a lifecycle");
        assert_close(
            &value(&got),
            &case["expected"],
            tolerance,
            &format!("lifecycle/{name}"),
        );
    }

    let invalid: SceneState = read(&doc["lifecycle"]["invalidBefore"]["state"]);
    let after: SceneState = read(&cases[0]["after"]);
    let error = diff_scene_lifecycle(&invalid, &after).expect_err("an invalid scene is refused");
    assert_eq!(
        error.to_string(),
        doc["lifecycle"]["invalidBefore"]["error"]
            .as_str()
            .expect("lifecycle error")
    );
}
