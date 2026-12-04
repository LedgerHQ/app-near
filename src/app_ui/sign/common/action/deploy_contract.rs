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

/// action type (1) + Contract SHA256 (1)
const MAX_FIELDS: usize = 2;

pub fn format<'b>(
    deploy_contract: &'b parsing::types::DeployContract,
    writer: &'_ mut FieldsWriter<'b, MAX_FIELDS>,
) {
    writer.push_field(ReviewField::new(Field {
        name: "Action type",
        value: "Deploy Contract",
    }));

    writer.push_field(ReviewField::new(Field {
        name: "Contract SHA256",
        value: deploy_contract.code_sha256.as_str(),
    }));
}
