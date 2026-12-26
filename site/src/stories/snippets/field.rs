use monoxus::Field;

rsx! {
    Field {
        name: "name",
        required: true,
        validation_mode: Field::ValidationMode::OnBlur,
        Field::Label {
            "Name"
        }
        Field::Control {
            placeholder: "Required",
        }
        Field::Error {
            r#match: Field::ErrorMatch::ValueMissing,
            "Please enter your name"
        }
        Field::Description {
            "Visible on your profile"
        }
    }
}