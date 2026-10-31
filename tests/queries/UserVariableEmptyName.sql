SELECT @;
SELECT @, 1, @+1;
SELECT @ x, @ 'y', @ `z`;
SELECT 1 FROM t WHERE a = @;
SET @ = 1, @ := 2;
SELECT 1 INTO @;
CREATE USER u@;
GRANT r@ TO u;
