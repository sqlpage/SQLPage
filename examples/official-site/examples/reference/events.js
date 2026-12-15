const events = new EventSource(
  "/reference/components/json/04-stream-server-sent-events.standalone.sql",
);
const customers = document.querySelector("#customers");
events.onmessage = (event) => {
  const row = JSON.parse(event.data);
  const item = document.createElement("li");
  item.textContent = row.name;
  customers.append(item);
};
events.onerror = () => {
  events.close();
  document.querySelector("#stream-status").textContent = customers.children
    .length
    ? "Stream closed."
    : "No customers received.";
};
