use monoxus::Label;

rsx! {
    div {
        Label {
            r#for: "label-demo-input",
            "First name"
        }
        input {
            id: "label-demo-input",
            r#type: "text",
            initial_value: "Alex Morgan",
            placeholder: "Enter first name",
        }
    }
}