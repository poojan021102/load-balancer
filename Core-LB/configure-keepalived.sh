#!/bin/bash

# configure-keepalived.sh
# This script reads environment variables and configures keepalived

set -e

# Default values
VRRP_STATE="${VRRP_STATE:-MASTER}"
VRRP_PRIORITY="${VRRP_PRIORITY:-101}"
VIRTUAL_IP_ADDRESS="${VIRTUAL_IP_ADDRESS:-172.28.0.100}"

echo "Configuring keepalived with the following values:"
echo "  VRRP_STATE: $VRRP_STATE"
echo "  VRRP_PRIORITY: $VRRP_PRIORITY"
echo "  VIRTUAL_IP_ADDRESS: $VIRTUAL_IP_ADDRESS"

# Use the template configuration file and substitute environment variables
TEMPLATE_CONF="/etc/keepalived/keepalived.conf.template"
KEEPALIVED_CONF="/etc/keepalived/keepalived.conf"

# Substitute environment variables in the template and write to keepalived.conf
sed -e "s|\${VRRP_STATE}|$VRRP_STATE|g" \
    -e "s|\${VRRP_PRIORITY}|$VRRP_PRIORITY|g" \
    -e "s|\${VIRTUAL_IP_ADDRESS}|$VIRTUAL_IP_ADDRESS|g" \
    "$TEMPLATE_CONF" > "$KEEPALIVED_CONF"

echo "Keepalived configuration created at $KEEPALIVED_CONF from template"

# Start keepalived in non-daemonize mode so it runs in the foreground
exec keepalived -n -l -f "$KEEPALIVED_CONF"
