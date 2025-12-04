-- wrk script for POST requests with JSON payload
-- Usage: wrk -t4 -c128 -d60s -s wrk-post.lua http://127.0.0.1:8080/apply/small

wrk.method = "POST"
wrk.headers["Content-Type"] = "application/json"

-- Read payload from file
local file = io.open("examples/small.json", "r")
if file then
    wrk.body = file:read("*a")
    file:close()
else
    print("Error: Could not open examples/small.json")
    os.exit(1)
end

-- Track response times and errors
local responses = {}
local errors = 0

function response(status, headers, body)
    if status ~= 200 then
        errors = errors + 1
        if errors <= 10 then
            print("Error response: " .. status .. " - " .. body)
        end
    else
        -- Parse timing headers if present
        local parse_time = headers["x-processing-time-us"]
        if parse_time then
            table.insert(responses, tonumber(parse_time))
        end
    end
end

function done(summary, latency, requests)
    print("\n--- Load Test Results ---")
    print("Total requests: " .. summary.requests)
    print("Total errors: " .. errors)
    print("Error rate: " .. string.format("%.2f%%", (errors / summary.requests) * 100))
    print("Requests/sec: " .. string.format("%.2f", summary.requests / (summary.duration / 1000000)))
    
    if #responses > 0 then
        table.sort(responses)
        local p50 = responses[math.ceil(#responses * 0.5)]
        local p95 = responses[math.ceil(#responses * 0.95)]
        local p99 = responses[math.ceil(#responses * 0.99)]
        print("\nServer Processing Times (microseconds):")
        print("P50: " .. p50)
        print("P95: " .. p95) 
        print("P99: " .. p99)
    end
end