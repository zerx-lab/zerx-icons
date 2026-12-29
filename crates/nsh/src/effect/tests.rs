use std::collections::BTreeMap;

use super::{
    effects::{ALL, PRELUDE, ZerxEffect},
    parse, program, slots,
};

/// WGSL 由 GLSL 机械转写而来,这里是唯一检查它能否编译的地方。
#[test]
fn every_effect_compiles() {
    for (name, effect) in ALL {
        let source = [super::UNIFORMS, PRELUDE, parse(effect).body, super::TAIL].concat();
        if let Err(error) = nsh_core::shader::Shader::compile(&source) {
            panic!("{name}: {error}");
        }
        program(effect);
    }
}

/// 参数按名称落进自己的槽,没给的保持特效的默认值。
#[test]
fn params_fill_their_slots() {
    let names: Vec<&str> = parse(ZerxEffect::SpectrumOrb).params.split(' ').map(|field| field.split_once('=').unwrap().0).collect();
    let slot = |name: &str| names.iter().position(|&other| other == name).unwrap();
    let own = slots(ZerxEffect::SpectrumOrb, &BTreeMap::new());
    assert_eq!((own[slot("glass")], own[slot("strands")]), (0.0, 4.0));
    let changed = slots(ZerxEffect::SpectrumOrb, &BTreeMap::from([("glass".to_owned(), 1.0), ("strands".to_owned(), 6.0)]));
    assert_eq!((changed[slot("glass")], changed[slot("strands")]), (1.0, 6.0));
    let differing = (0..own.len()).filter(|&index| own[index] != changed[index]).count();
    assert_eq!(differing, 2);
}
