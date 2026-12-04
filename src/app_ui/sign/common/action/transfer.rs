use crate::{
    parsing::{self},
    utils::types::review_field::ReviewField,
};
#[cfg(any(
    ledger_device = "stax",
    ledger_device = "flex",
    ledger_device = "apex_p"
))]
use ledger_device_sdk::nbgl::Field;
#[cfg(any(ledger_device = "nanox", ledger_device = "nanosplus"))]
use ledger_device_sdk::ui::gadgets::Field;

use near_token::TokenBuffer;

use crate::app_ui::fields_writer::FieldsWriter;

pub struct FieldsContext {
    pub amount_buffer: TokenBuffer,
}

impl FieldsContext {
    pub fn new() -> Self {
        Self {
            amount_buffer: TokenBuffer::new(),
        }
    }
}

/// action type (1) + Amount (1)
const MAX_FIELDS: usize = 2;

pub fn format<'b, 'a: 'b>(
    transfer: &parsing::types::Transfer,
    field_context: &'a mut FieldsContext,
    writer: &'_ mut FieldsWriter<'b, MAX_FIELDS>,
) {
    writer.push_field(ReviewField::new(Field {
        name: "Action type",
        value: "Transfer",
    }));

    transfer
        .deposit
        .display_as_buffer(&mut field_context.amount_buffer);

    writer.push_field(ReviewField::new(Field {
        name: "Amount",
        value: field_context.amount_buffer.as_str(),
    }));
}
