use super::*;

#[test]
fn the_images_list_names_units_as_systemd_writes_them() {
    let list = "# Our own apps.\ncom.rougeos.Files\n\n  org.a.my-app # one\n";
    assert_eq!(units_of(list), ["app-com.rougeos.Files.service", "app-org.a.my\\x2dapp.service"]);
}
