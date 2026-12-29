//! One loopback page and a Connect bidi RPC over WebSocket. Hyper and Connect
//! run on a helper thread. The caller retains ownership of every VST3 object.
use crate::wire::{self, reply::Result as Reply, request::Command};
use bytes::Bytes;
use connectrpc::{
    CodecFormat, ConnectError, ConnectRpcBody, ConnectRpcService, Dispatcher, EncodedBody, Limits,
    MethodDescriptor, Payload, RequestContext, Response,
    dispatcher::{self, RequestStream, StreamingResult, UnaryResult},
    websocket::WebSocketConfig,
};
use futures::{StreamExt, future, stream};
use http_body_util::Full;
use hyper::{
    Request, Response as HttpResponse, StatusCode, Uri, body::Incoming, header,
    server::conn::http1, service::service_fn,
};
use hyper_util::rt::{TokioIo, TokioTimer};
use prost::Message;
use std::{
    convert::Infallible,
    fs::File,
    io::{self, Read},
    net::{Ipv4Addr, TcpListener},
    sync::Arc,
    thread,
    time::Duration,
};
use tokio::sync::{mpsc, oneshot};
use tower_service::Service;

const PROCEDURE: &str = "music.v1.Player/Exchange";
const LIMIT: usize = 64 * 1024;

struct Call {
    command: Command,
    reply: oneshot::Sender<io::Result<Reply>>,
}

struct Player(mpsc::Sender<Call>);

impl Dispatcher for Player {
    fn lookup(&self, path: &str) -> Option<MethodDescriptor> {
        (path == PROCEDURE).then(MethodDescriptor::bidi_streaming)
    }

    fn call_unary(&self, path: &str, _: RequestContext, _: Payload, _: CodecFormat) -> UnaryResult {
        dispatcher::unimplemented_unary(path)
    }

    fn call_server_streaming(
        &self,
        path: &str,
        _: RequestContext,
        _: Bytes,
        _: CodecFormat,
    ) -> StreamingResult {
        dispatcher::unimplemented_streaming(path)
    }

    fn call_client_streaming(
        &self,
        path: &str,
        _: RequestContext,
        _: RequestStream,
        _: CodecFormat,
    ) -> UnaryResult {
        dispatcher::unimplemented_unary(path)
    }

    fn call_bidi_streaming(
        &self,
        path: &str,
        _: RequestContext,
        requests: RequestStream,
        format: CodecFormat,
    ) -> StreamingResult {
        if path != PROCEDURE || !matches!(format, CodecFormat::Proto) {
            return dispatcher::unimplemented_streaming(path);
        }

        let sender = self.0.clone();

        // Request the next packet only after replying to the previous one.
        let responses = stream::try_unfold(Some(requests), move |pending| {
            let sender = sender.clone();

            async move {
                let Some(mut requests) = pending else {
                    return Ok(None);
                };

                let Some(packet) = requests.next().await else {
                    return Ok(None);
                };

                let command = wire::Request::decode(packet?)
                    .map_err(|_| ConnectError::invalid_argument("Invalid player request"))?
                    .command
                    .ok_or_else(|| ConnectError::invalid_argument("Expected a player command"))?;

                let (reply, receive) = oneshot::channel();

                sender
                    .send(Call { command, reply })
                    .await
                    .map_err(|_| ConnectError::unavailable("Player stopped"))?;

                let result = receive
                    .await
                    .map_err(|_| ConnectError::unavailable("Player stopped"))?;
                let shutdown = matches!(result, Ok(Reply::Shutdown(_)));

                let response = wire::Reply {
                    result: Some(result.unwrap_or_else(|error| Reply::Error(error.to_string()))),
                };

                let body = EncodedBody::Contiguous(response.encode_to_vec().into());

                Ok(Some((body, (!shutdown).then_some(requests))))
            }
        });

        Box::pin(async move { Response::stream_ok(responses) })
    }
}

struct Session {
    host: String,
    path: String,
    html: Bytes,
    service: ConnectRpcService<Player>,
}

impl Session {
    fn new(host: String, html: &str, sender: mpsc::Sender<Call>) -> io::Result<Self> {
        let mut token = [0u8; 24];
        File::open("/dev/urandom")?.read_exact(&mut token)?;

        let hex: String = token.iter().map(|b| format!("{b:02x}")).collect();

        let service = ConnectRpcService::new(Player(sender))
            .with_limits(Limits::default().with_max_message_size(LIMIT))
            .with_websocket(WebSocketConfig::new());

        Ok(Self {
            host,
            path: format!("/{hex}/"),
            html: Bytes::copy_from_slice(html.as_bytes()),
            service,
        })
    }

    fn url(&self) -> String {
        format!("http://{}{}", self.host, self.path)
    }

    fn permitted<B>(&self, request: &Request<B>) -> bool {
        let headers = request.headers();
        let origin = format!("http://{}", self.host);

        if request.method() != hyper::Method::GET
            || request.uri().authority().is_some()
            || request.uri().query().is_some()
            || headers.get_all(header::HOST).iter().count() != 1
            || headers
                .get(header::HOST)
                .is_none_or(|host| host != self.host.as_str())
            || headers.get_all(header::ORIGIN).iter().count() > 1
            || headers
                .get(header::ORIGIN)
                .is_some_and(|v| v != origin.as_str())
        {
            return false;
        }

        if request.uri().path() == self.path {
            return !headers.contains_key(header::UPGRADE);
        }

        request.uri().path() == format!("{}{PROCEDURE}", self.path)
            && headers.contains_key(header::ORIGIN)
            && headers
                .get(header::UPGRADE)
                .is_some_and(|v| v.as_bytes().eq_ignore_ascii_case(b"websocket"))
            && headers
                .get("sec-fetch-site")
                .is_none_or(|v| v == "same-origin")
    }

    async fn respond(
        &self,
        mut request: Request<Incoming>,
    ) -> Result<HttpResponse<ConnectRpcBody>, Infallible> {
        if !self.permitted(&request) {
            let mut denied = HttpResponse::new(ConnectRpcBody::Full(Full::new(Bytes::new())));
            *denied.status_mut() = StatusCode::FORBIDDEN;

            return Ok(denied);
        }

        if request.uri().path() == self.path {
            let policy = format!(
                "default-src 'none'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'; \
                 script-src 'unsafe-inline' blob:; style-src 'unsafe-inline'; connect-src ws://{}; \
                 img-src data:; worker-src blob:; media-src blob:",
                self.host
            );

            let response = HttpResponse::builder()
                .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
                .header(header::CACHE_CONTROL, "no-store")
                .header("referrer-policy", "no-referrer")
                .header("x-content-type-options", "nosniff")
                .header("content-security-policy", policy)
                .body(ConnectRpcBody::Full(Full::new(self.html.clone())))
                .expect("static response headers and loopback address");

            return Ok(response);
        }

        *request.uri_mut() = Uri::from_static("/music.v1.Player/Exchange");

        self.service.clone().call(request).await
    }
}

async fn listen(socket: TcpListener, session: Arc<Session>) -> io::Result<()> {
    let listener = tokio::net::TcpListener::from_std(socket)?;

    loop {
        let (stream, _) = listener.accept().await?;
        stream.set_nodelay(true)?;
        let session = session.clone();

        tokio::spawn(async move {
            let service = service_fn(move |request| {
                let owner = session.clone();

                async move { owner.respond(request).await }
            });

            // Upgrade failures and closed tabs must not exit the player.
            let _ = http1::Builder::new()
                .timer(TokioTimer::new())
                .header_read_timeout(Duration::from_secs(5))
                .serve_connection(TokioIo::new(stream), service)
                .with_upgrades()
                .await;
        });
    }
}

pub(crate) fn serve(
    html: &str,
    handle: impl FnMut(Command) -> io::Result<Reply>,
) -> io::Result<()> {
    let socket = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;

    run(socket, html, handle)
}

fn run(
    socket: TcpListener,
    html: &str,
    mut handle: impl FnMut(Command) -> io::Result<Reply>,
) -> io::Result<()> {
    socket.set_nonblocking(true)?;

    let (send, mut receive) = mpsc::channel(8);
    let (shutdown, stop) = oneshot::channel::<()>();
    let session = Session::new(socket.local_addr()?.to_string(), html, send)?;

    eprintln!("VST3 player  {}", session.url());

    let worker = thread::spawn(move || {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?
            .block_on(async {
                match future::select(Box::pin(listen(socket, Arc::new(session))), stop).await {
                    future::Either::Left((result, _)) => result,
                    future::Either::Right(_) => {
                        // Give Connect time to flush the final body and status.
                        tokio::time::sleep(Duration::from_millis(150)).await;

                        Ok(())
                    }
                }
            })
    });

    while let Some(call) = receive.blocking_recv() {
        if call.reply.is_closed() {
            continue;
        }

        let result = handle(call.command);
        let done = matches!(result, Ok(Reply::Shutdown(_)));
        let _ = call.reply.send(result);

        if done {
            break;
        }
    }

    let _ = shutdown.send(());

    worker
        .join()
        .map_err(|_| io::Error::other("Player server panicked"))?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_session_page_and_its_websocket_are_accessible() {
        let host = "127.0.0.1:5060";
        let origin = format!("http://{host}");
        let session = Session::new(host.into(), "", mpsc::channel(1).0).unwrap();
        let endpoint = format!("{}{PROCEDURE}", session.path);

        let page = Request::get(&session.path)
            .header(header::HOST, host)
            .body(())
            .unwrap();

        assert!(session.permitted(&page));

        let websocket = |path: &str| {
            Request::get(path)
                .header(header::HOST, host)
                .header(header::ORIGIN, &origin)
                .header(header::UPGRADE, "websocket")
                .header(header::CONNECTION, "upgrade")
                .body(())
                .unwrap()
        };

        assert!(session.permitted(&websocket(&endpoint)));
        assert!(!session.permitted(&websocket(&format!("/{PROCEDURE}"))));
        assert!(!session.permitted(&websocket(&format!("{endpoint}?path=other"))));
        assert!(!session.permitted(&websocket(&session.path)));

        for name in [header::HOST, header::ORIGIN, header::UPGRADE] {
            let mut request = websocket(&endpoint);
            request.headers_mut().remove(&name);
            assert!(!session.permitted(&request));

            request
                .headers_mut()
                .insert(name, "invalid".parse().unwrap());
            assert!(!session.permitted(&request));
        }

        let mut request = websocket(&endpoint);
        request
            .headers_mut()
            .append(header::ORIGIN, origin.parse().unwrap());
        assert!(!session.permitted(&request));
    }

    #[test]
    fn exchange_preserves_order_empty_pcm_and_recoverable_errors() {
        let (sender, mut receiver) = mpsc::channel(1);
        let player = Player(sender);

        let commands = stream::iter((0..5).map(|session| {
            let envelope = wire::Request {
                command: Some(Command::Pull(wire::Session { session })),
            };

            Ok(Bytes::from(envelope.encode_to_vec()))
        }));

        let exchange = async {
            let result = player
                .call_bidi_streaming(
                    PROCEDURE,
                    RequestContext::new(Default::default()),
                    Box::pin(commands),
                    CodecFormat::Proto,
                )
                .await
                .unwrap();

            result
                .body
                .map(|packet| {
                    wire::Reply::decode(packet.unwrap().into_contiguous())
                        .unwrap()
                        .result
                        .unwrap()
                })
                .collect::<Vec<_>>()
                .await
        };

        let callback = async {
            let replies = [
                Ok(Reply::Audio(vec![0, 255])),
                Err(io::Error::other("stale")),
                Ok(Reply::Audio(Vec::new())),
                Ok(Reply::Shutdown(wire::Empty {})),
            ];

            for (index, reply) in replies.into_iter().enumerate() {
                let call = receiver.recv().await.unwrap();
                let expected = Command::Pull(wire::Session {
                    session: index as u64,
                });
                assert_eq!(call.command, expected);

                assert!(call.reply.send(reply).is_ok());
            }
        };

        let (replies, ()) = futures::executor::block_on(future::join(exchange, callback));

        assert_eq!(
            replies,
            [
                Reply::Audio(vec![0, 255]),
                Reply::Error("stale".into()),
                Reply::Audio(Vec::new()),
                Reply::Shutdown(wire::Empty {}),
            ]
        );
    }
}
