//! Which module `#[cgp_type]` names for a short name.

use cargo_cgp_item_names::is_short_name_path;

// Property: the module is the one that the macro writes by default, whose name is that of the
//   provider trait in snake case: for a name of one word, of several, with a run of capitals, and
//   with a digit. No other module of the list is that of the name.
#[test]
fn each_name_has_the_module_of_its_provider_trait() {
    let pairs = [
        ("Scalar", "scalar_type_provider"),
        ("ErrorDetail", "error_detail_type_provider"),
        ("HTTPClient", "http_client_type_provider"),
        ("Vec3", "vec3_type_provider"),
        ("Type", "type_type_provider"),
    ];
    for (name, _) in pairs {
        for (other, module) in pairs {
            let found = is_short_name_path(module, name);
            assert_eq!(found, name == other, "`{module}::{name}`");
        }
    }
}

// Property: a module that the program named, by a provider trait of its own name, is not found, and
//   neither is one that only begins or ends alike. An empty name has no module.
#[test]
fn another_module_is_not_that_of_a_short_name() {
    for (module, name) in [
        ("provide_scalar", "Scalar"),
        ("scalar", "Scalar"),
        ("scalar_type", "Scalar"),
        ("my_scalar_type_provider", "Scalar"),
        ("scalar_type_provider_2", "Scalar"),
        ("type_provider", "Type"),
        ("type_provider", ""),
        ("", ""),
    ] {
        assert!(!is_short_name_path(module, name), "`{module}::{name}`");
    }
}
