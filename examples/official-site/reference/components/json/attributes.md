## Top level attributes

 - **contents** (TEXT): A single JSON payload to send. You can use your database's built-in json functions to build the value to enter here. If not provided, the contents will be taken from the next SQL statements and rendered as a JSON array.
 - **type** (TEXT): The type of the JSON payload to send: "array", "jsonlines", or "sse".
   In "array" mode, each query result is rendered as a JSON object in a single top-level array.
   In "jsonlines" mode, results are rendered as JSON objects in separate lines, without a top-level array.
   In "sse" mode, results are rendered as JSON objects in separate lines, prefixed by "data: ", which allows you to read the results as server-sent events in real-time from javascript.
