use std::process::Command;

#[test]
fn openapi_commands_print_equivalent_documents() {
    let mut documents = Vec::new();
    for command in ["openapi", "openapi.json", "openapi.yaml", "openapi.yml"] {
        let output = Command::new(env!("CARGO_BIN_EXE_poopd"))
            .arg(command)
            .output()
            .unwrap();
        assert!(output.status.success(), "{command}: {:?}", output.stderr);
        assert!(output.stderr.is_empty());
        let document: serde_json::Value = if command.ends_with(".json") {
            serde_json::from_slice(&output.stdout).unwrap()
        } else {
            serde_norway::from_slice(&output.stdout).unwrap()
        };
        assert!(document["paths"]["/api/attributes"]["get"].is_object());
        assert!(document["paths"]["/api/openapi.json"]["get"].is_object());
        documents.push(document);
    }
    assert!(documents.windows(2).all(|pair| pair[0] == pair[1]));
}
