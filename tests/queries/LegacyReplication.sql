ALTER INSTANCE ROTATE INNODB MASTER KEY;
SELECT master_host, master_bind, master_ssl_verify_server_cert FROM master;
