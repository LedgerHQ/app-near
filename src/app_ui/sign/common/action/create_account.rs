use crate::{parsing, utils::types::review_field::ReviewField};
#[cfg(any(
    ledger_device = "stax",
    ledger_device = "flex",
    ledger_device = "apex_p"
))]
use ledger_device_sdk::nbgl::Field;
#[cfg(any(ledger_device = "nanox", ledger_device = "nanosplus"))]
use ledger_device_sdk::ui::gadgets::Field;

use crate::app_ui::fields_writer::FieldsWriter;

/// action type (1)
const MAX_FIELDS: usize = 1;
pub fn format(
    _create_account: &parsing::types::CreateAccount,
    writer: &'_ mut FieldsWriter<'_, MAX_FIELDS>,
) {
    writer.push_field(ReviewField::new(Field {
        name: "Action type",
        value: "Create Account",
    }));
}
