self.addEventListener("message", (event) => {
  const data = event.data || {};
  event.waitUntil(
    self.registration.showNotification(data.title || "Worker", {
      body: data.body || "Service worker",
    }),
  );
});
