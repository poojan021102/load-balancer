use std::time::Duration;

use db::DBRepository;
use hash_lib::{RendezvousHasher, Sha256Hash};
use tokio::{
    io::copy_bidirectional,
    net::{TcpListener, TcpStream},
    time::timeout,
};
use tracing::{error, info};

pub struct LoadBalancerCore {
    db_repository: DBRepository,
}

impl LoadBalancerCore {
    pub fn new(db_repository: DBRepository) -> Self {
        Self { db_repository }
    }
    pub async fn start(&self, port: String) {
        let listener = TcpListener::bind(format!("0.0.0.0:{}", port)).await;
        if let Err(e) = listener {
            error!(
                "Unable to start load balancer on 0.0.0.0:8080, {}",
                e.to_string()
            );
            return;
        }
        info!("L4 Load Balancer running on 0.0.0.0:8080");
        let listener = listener.unwrap();
        loop {
            let client_info = listener.accept().await;
            if let Err(e) = client_info {
                error!("Got error: {}", e.to_string());
                continue;
            }
            let (client_socket, client_address) = client_info.unwrap();
            let db_repository = self.db_repository.clone();
            tokio::spawn(async move {
                let lb_core = LoadBalancerCore::new(db_repository);
                lb_core
                    .handle_new_connection(client_socket, client_address.to_string())
                    .await;
            });
        }
    }
    async fn handle_new_connection(&self, mut client_socket: TcpStream, key: String) {
        let backend_server_repository = self.db_repository.backend_server_repository();
        let all_servers = backend_server_repository
            .get_all_healthy_backend_servers()
            .await;
        if let Err(e) = all_servers {
            error!("Unable to fetch backend servers: {}", e.to_string());
            return;
        }

        let all_servers: Vec<String> = all_servers
            .unwrap()
            .into_iter()
            .map(|(host, port)| host + ":" + &port)
            .collect();

        // Sort the servers according to its weight
        let sorted_servers = self.sort_servers(all_servers, key).await;

        let total_servers = sorted_servers.len();

        info!("Fetched {} servers", total_servers.to_string());

        for index in 0..total_servers {
            let connect_result = timeout(
                Duration::from_secs(2),
                TcpStream::connect(&sorted_servers[index]),
            )
            .await;
            if let Err(_e) = connect_result {
                error!("Timeout to connect to {}", sorted_servers[index]);
                continue;
            }
            let connect_result = connect_result.unwrap();
            if let Err(e) = connect_result {
                error!(
                    "Connection error for {}, {}",
                    sorted_servers[index],
                    e.to_string()
                );
                continue;
            }
            let mut backend_connection = connect_result.unwrap();
            let _ = copy_bidirectional(&mut backend_connection, &mut client_socket).await;
            return;
        }
        error!("None of the backend servers seems to be healthy");
    }

    async fn sort_servers(&self, all_servers: Vec<String>, key: String) -> Vec<String> {
        info!("Got key: {}", key);
        let hasher = RendezvousHasher::new(Sha256Hash);
        hasher.sort_nodes(all_servers, key).await
    }
}
