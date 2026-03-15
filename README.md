# Load Balancer Project

A high-performance, distributed load balancer system built in Rust with high availability support using VRRP (Virtual Router Redundancy Protocol).

## Overview

This project implements a production-ready load balancer capable of distributing traffic across multiple backend servers with automatic failover capabilities. It features a robust architecture with:

- **Distributed Load Balancing** - Core load balancer instances with automatic failover
- **High Availability** - VRRP-based redundancy with MASTER/SLAVE configuration
- **Health Monitoring** - Periodic health checks on backend servers
- **RESTful API** - OpenAPI/Swagger documented management interface
- **Containerized Deployment** - Docker Compose for easy orchestration

## Architecture

The system consists of four main components:

![Load Balancer Architecture](Architecture%20Diagram.png)

### Core Components

#### 1. **Core-LB** - Load Balancer Core

- Main load balancing engine using consistent hashing
- VRRP-based high availability with Keepalived
- Two instances: one as MASTER (priority 101) and one as SLAVE (priority 100)
- Automatic failover with virtual IP (172.28.0.100)
- Database-driven backend server management
- Listens on port 8080

#### 2. **lb-api** - Management API

- RESTful API for managing backend servers
- OpenAPI/Swagger UI for API documentation
- Database connectivity using SQLx with PostgreSQL
- Manages server registration, deregistration, and tagging
- Listens on port 8081

#### 3. **LB-Health-Checker-Cron** - Health Monitoring

- Periodic health checks on all registered backend servers
- Configurable check interval (default: every 1 minute)
- Marks unhealthy servers and prevents traffic routing
- Database-backed health status tracking

#### 4. **Database Layer**

- PostgreSQL for persistent storage
- Tracks backend servers, their health status, and tags
- Supports migrations for schema management

#### 5. **Backend Services**

- Sample Python servers (server1, server2) for testing
- Minimal implementation to simulate production backend services

## Prerequisites

- **Docker**
- **Docker Compose**
- **Rust** - Only needed if building locally without Docker
- **PostgreSQL** (optional, included in Docker Compose)

## Quick Start

### Using Docker Compose (Recommended)

1. **Clone and navigate to the project:**

   ```bash
   cd load-balancer
   ```

2. **Start all services:**

   ```bash
   docker-compose up -d
   ```

3. **Verify services are running:**

   ```bash
   docker-compose ps
   ```

4. **Access the API:**
   - Management API: http://localhost:8081
   - API Documentation: http://localhost:8081/docs
   - Load Balancer: http://172.28.0.100:8080 (or http://localhost:8080)

### Local Development (Without Docker)

1. **Set up environment variables:**

   ```bash
   # Create .env file in Core-LB directory
   DATABASE_URL=postgres://admin:admin@localhost:5432/load_balancer_data
   LB_PORT=8080
   VRRP_STATE=MASTER
   VRRP_PRIORITY=101
   VIRTUAL_IP_ADDRESS=172.28.0.100
   ```

2. **Build and run each service:**

   ```bash
   # Core Load Balancer
   cd Core-LB
   cargo build --release
   cargo run

   # API Service (in another terminal)
   cd lb-api
   cargo build --release
   cargo run

   # Health Checker (in another terminal)
   cd LB-Health-Checker-Cron
   cargo build --release
   cargo run
   ```

## API Endpoints

The management API provides the following endpoints:

### Servers Management

- `GET /servers` - List all backend servers
- `POST /servers` - Register a new backend server
  configuration
- `DELETE /servers` - Remove a server

### Documentation

- `GET /docs` - Swagger UI documentation

## Configuration

### Environment Variables

**Core-LB:**

- `DATABASE_URL` - PostgreSQL connection string
- `LB_PORT` - Port for load balancer (default: 8080)
- `VRRP_STATE` - MASTER or SLAVE
- `VRRP_PRIORITY` - Priority for VRRP election (higher = preferred)
- `VIRTUAL_IP_ADDRESS` - Virtual IP managed by VRRP

**lb-api:**

- `DATABASE_URL` - PostgreSQL connection string
- `LB_API_PORT` - API port (default: 8081)

**LB-Health-Checker-Cron:**

- `DATABASE_URL` - PostgreSQL connection string
- `MINUTES` - Health check interval in minutes (default: 1)

## Technology Stack

- **Language:** Rust
- **Web Frameworks:** Poem (API), Tokio (async runtime)
- **Database:** PostgreSQL with SQLx
- **ORM:** SeaORM
- **High Availability:** Keepalived with VRRP
- **Hashing:** SHA-2 for consistent hashing
- **API Documentation:** OpenAPI/Swagger
- **Containerization:** Docker & Docker Compose
- **Logging:** Tracing framework

## Future Enhancements

- [ ] WebSocket-based real-time monitoring dashboard
- [ ] Advanced load balancing algorithms (weighted round-robin, least connections)
- [ ] Automatic backend server discovery
- [ ] TLS/SSL termination
- [ ] Rate limiting and DDoS protection
- [ ] Metrics export (Prometheus compatibility)
- [ ] Distributed session management
