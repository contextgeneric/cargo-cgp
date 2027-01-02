//! The name of the namespace or the table that an entry registers into.

use cargo_cgp_rustc_keys::render_lookup_trait;
use rustc_middle::ty::print::with_forced_trimmed_paths;

use crate::rustc_keys::support::{trait_named, with_subject};

// Property: the name is that of the trait, with the arguments that come before the table and
//   without the table, whichever macro wrote the entry.
#[test]
fn a_namespace_reads_as_a_program_names_it() {
    let items = "use cgp::core::component::DefaultImpls1;\n\
                 pub struct Any;\n\
                 cgp_namespace! { new ShopNs { String: Any } }\n\
                 cgp_namespace! { new ChildNs: ShopNs {} }\n\
                 #[cgp_component(Shower)]\n\
                 pub trait CanShow<Item> { fn show(&self, item: Item); }\n\
                 #[cgp_impl(new ShowText)]\n\
                 #[default_impl(String in DefaultImpls1<ShowerComponent>)]\n\
                 impl Shower<String> { fn show(&self, _item: String) {} }";
    with_subject(items, "Subject = Any", |cx, _, _| {
        for (name, expected) in [
            ("ShopNs", "ShopNs"),
            ("ChildNs", "ChildNs"),
            ("DefaultImpls1", "DefaultImpls1<ShowerComponent>"),
        ] {
            let mut impls = cx.tcx.all_impls(trait_named(cx.tcx, name));
            let own = impls.find(|did| did.is_local()).expect("the entry");
            let shown = with_forced_trimmed_paths!(render_lookup_trait(cx.tcx, own));
            assert_eq!(shown, expected);
        }
    });
}
