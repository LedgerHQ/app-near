#[cfg(any(
    ledger_device = "stax",
    ledger_device = "flex",
    ledger_device = "apex_p"
))]
use ledger_device_sdk::nbgl::Field;
#[cfg(any(ledger_device = "nanox", ledger_device = "nanosplus"))]
use ledger_device_sdk::ui::gadgets::Field;

use crate::{
    app_ui::fields_writer::FieldsWriter, parsing, sign_ui::common::tx_public_key_context,
    utils::types::review_field::ReviewField,
};

/// action type(1) + Public Key (1)
const MAX_FIELDS: usize = 2;

pub fn format<'b, 'a: 'b>(
    delete_key: &parsing::types::DeleteKey,
    field_context: &'a mut tx_public_key_context::FieldsContext,
    writer: &'_ mut FieldsWriter<'b, MAX_FIELDS>,
) {
    field_context.format_public_key(&delete_key.public_key);
    writer.push_field(ReviewField::new(Field {
        name: "Action type",
        value: "Delete Key",
    }));

    writer.push_field(ReviewField::new(Field {
        name: "Public Key",
        value: field_context.as_str(),
    }));
}
