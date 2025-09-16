use std::{env, ffi::OsStr};
use std::net::{SocketAddr, ToSocketAddrs};
use tokio::task;
use tokio::net::{UdpSocket, TcpListener, TcpSocket, TcpStream};

use stunclient::StunClient;


fn get_var_bool<K>(key: K) -> bool
where K: AsRef<OsStr>
{
	if env::var(key).unwrap_or("0".to_string()) == "1" {true} else {false}
}

async fn get_my_addr() -> Option<SocketAddr> {
	let stun_server = "stun.sipnet.ru:3478"
		.to_socket_addrs().unwrap()
		.filter(|x| x.is_ipv4()).next().unwrap();
	let Ok(socket) = UdpSocket::bind("0.0.0.0:0").await else {
		println!("Ошибка 00-0002"); return None;};
	
	let client = StunClient::new(stun_server);
	let Ok(response) = client.query_external_address_async(&socket).await else {
		println!("Ошибка 00-0003"); return None;};

	Some(response)
}

#[tokio::main]
async fn main() {
	let is_mobile = get_var_bool("VPN");
	let is_server = get_var_bool("SERVER");

	// если мобильный - создать юнит для перенаправления
	if is_mobile {
		let jh0 = task::spawn(vpn_server());
	}

	// создать юнит для пробития нат
	if let Some(addr) = get_my_addr().await {
		println!("{:?}", addr);
	}
}

async fn vpn_server() {

}