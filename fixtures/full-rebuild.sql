SELECT day, region, SUM(amount_minor) AS amount_minor
FROM sales
GROUP BY day, region
ORDER BY day, region;
