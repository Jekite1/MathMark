
use mathmark::App;

fn main() {
    #[cfg(not(feature = "server"))]
    dioxus::fullstack::set_server_url("http://192.168.10.81:8080");

    dioxus::launch(App);
}
