use sofortcraft::server::config::ServerConfig;
use sofortcraft::server::server_type::ServerType;

fn main() {
    println!("Sofortcraft");
    let mut survival = ServerConfig::new(
        "survival".to_string(),
        "1.21.1".to_string(),
        ServerType::Vanilla,
        25565,
        4096,
        None,
        false,
    );
    println!();
    survival.print_info();

    survival.set_memory(8192);
    survival.set_name("creative");
    survival.set_server_type(ServerType::Paper);
    survival.set_description("Creative Server");
    survival.accept_eula();
    println!();
    survival.print_info();

    survival.set_name("");
    survival.clear_description();
    println!();
    survival.print_info();

    survival.set_name("hardcore");
    survival.set_version("");
    println!();
    survival.print_info();

    survival.set_version("1.21.1");
    survival.set_memory(0);
    println!();
    survival.print_info();
}
