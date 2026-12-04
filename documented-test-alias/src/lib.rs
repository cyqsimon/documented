#![cfg(test)]

use documented_alias::{docs_const, Documented, DocumentedFields, DocumentedVariants, Error};

#[test]
fn documented_works() {
    /// 69
    #[derive(Documented)]
    struct Nice;

    assert_eq!(Nice::DOCS, "69");
}

#[test]
fn documented_fields_works() {
    #[derive(DocumentedFields)]
    #[allow(dead_code)]
    struct Foo {
        /// 1
        first: i32,
        /// 2
        second: i32,
    }

    assert_eq!(Foo::FIELD_DOCS.len(), 2);
    assert_eq!(Foo::get_field_docs("first"), Ok("1"));
    assert_eq!(Foo::get_field_docs("second"), Ok("2"));
    assert_eq!(
        Foo::get_field_docs("third"),
        Err(Error::NoSuchField("third".into()))
    );
}

#[test]
fn documented_variants_works() {
    #[derive(DocumentedVariants)]
    enum Foo {
        /// 1
        First,
        /// 2
        Second,
    }

    assert_eq!(Foo::First.get_variant_docs(), "1");
    assert_eq!(Foo::Second.get_variant_docs(), "2");
}

#[test]
fn docs_const_works() {
    /// This is a test function
    #[docs_const]
    #[allow(dead_code)]
    fn test_fn() {}

    assert_eq!(TEST_FN_DOCS, "This is a test function");
}
