//! The questions on the traits of extensible data, answered by the compiler's context.

use cargo_cgp_facts::{CanNameDataDerive as _, CanRecognizeDataTrait as _};

use crate::rustc_data_traits::support::{trait_named, with_subject};

// Property: a trait of CGP's extensible data counts, a field access and a cast included, and no
//   other does, a program's own of the same name included. Each has the one derive that implements
//   it, if a derive alone does.
#[test]
fn a_data_trait_is_known_with_its_derive() {
    let items = "pub mod own { pub trait HasBuilder {} }";
    with_subject(items, "Subject = u8", |cx, _, _| {
        for (name, is_data, derive) in [
            ("HasFields", true, Some("HasFields")),
            ("HasExtractorRef", true, Some("ExtractField")),
            ("IntoBuilder", true, Some("BuildField")),
            ("FromVariant", true, Some("FromVariant")),
            ("CanUpcast", true, None),
            ("HasField", true, None),
            ("DelegateComponent", false, None),
            ("Clone", false, None),
        ] {
            let trait_did = trait_named(cx.tcx, name);
            assert_eq!(cx.is_data_trait(trait_did), is_data, "`{name}`");
            assert_eq!(cx.data_derive(trait_did), derive, "the derive of `{name}`");
        }
        let own = cx
            .tcx
            .all_traits_including_private()
            .find(|&did| did.is_local() && cx.tcx.item_name(did).as_str() == "HasBuilder")
            .expect("the source declares a `HasBuilder`");
        assert!(!cx.is_data_trait(own));
        assert_eq!(cx.data_derive(own), None);
    });
}
