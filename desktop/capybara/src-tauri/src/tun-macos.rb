# Runs as the desktop user. Only the fixed network setup below enters the macOS authorization dialog.
require 'socket'
require 'tmpdir'

setup = <<~'SETUP'
  require 'socket'
  peer = UNIXSocket.new(ARGV.fetch(0))
  tun = Socket.new(Socket::AF_SYSTEM, Socket::SOCK_DGRAM, 2)
  control = [0, 'com.apple.net.utun_control'].pack('Ia96')
  tun.ioctl(0xc0644e03, control) # CTLIOCGINFO
  tun.connect([32, 32, 2, control.unpack1('I'), 0, 0, 0, 0, 0, 0].pack('CCS I7'))
  name = tun.getsockopt(2, 2).data.delete("\0")
  abort unless /\Autun\d+\z/.match?(name)
  def run(*args)
    abort unless system(*args, out: File::NULL, err: File::NULL)
  end
  run('/sbin/ifconfig', name, 'inet', '198.18.0.1', '198.18.0.1', 'netmask', '255.255.255.252', 'mtu', '1500', 'up')
  run('/sbin/ifconfig', name, 'inet6', 'fdfe:dcba:9876::1/126', 'alias')
  [['-inet', '0.0.0.0/1'], ['-inet', '128.0.0.0/1'],
   ['-inet6', '::/1'], ['-inet6', '8000::/1']].each do |family, prefix|
    run('/sbin/route', '-n', 'add', family, prefix, '-interface', name)
  end
  # Temporary resolver disappears when this scutil session closes. Only this process writes to it.
  key = "State:/Network/Service/Capybara-#{name}/DNS"
  IO.popen(['/usr/sbin/scutil'], 'w') do |store|
    store.puts("d.init\nd.add ServerAddresses * 198.18.0.2\nd.add SupplementalMatchDomains * \"\"\nd.add SupplementalMatchOrders * # 1\nadd #{key} temporary")
    store.flush
    visible = 20.times.any? do
      result = IO.popen(['/usr/sbin/scutil'], 'r+') { |s| s.puts("show #{key}"); s.close_write; s.read }
      break true if result.include?('198.18.0.2')
      sleep 0.05
      false
    end
    abort unless visible
    peer.send_io(tun)
    tun.close
    # The core inherits the peer socket. Its exit (including a crash) releases DNS.
    peer.read(1)
  end
SETUP

authorize = <<~'APPLESCRIPT'
  on run argv
    set cmd to "cd / && /usr/bin/env -i PATH=/usr/bin:/bin:/usr/sbin:/sbin HOME=/var/root /usr/bin/ruby --disable-gems -e " & quoted form of (item 1 of argv) & " -- " & quoted form of (item 2 of argv)
    do shell script cmd with prompt "允许卡皮巴拉为本次连接创建本机 TUN 网卡和临时 DNS？" with administrator privileges
  end run
APPLESCRIPT

tun = peer = nil
Dir.mktmpdir('capybara-tun-', '/private/tmp') do |dir|
  path = File.join(dir, 'control')
  UNIXServer.open(path) do |server|
    pid = Process.spawn('/usr/bin/osascript', '-e', authorize, setup, path)
    until IO.select([server], nil, nil, 0.2)
      exit 77 if Process.waitpid(pid, Process::WNOHANG)
    end
    peer = server.accept
    exit 77 unless peer.getpeereid.first == 0
    tun = peer.recv_io
  end
end
# exec preserves the ordinary user's credentials and the PID watched by the native worker.
exec(*ARGV, 3 => tun, 4 => peer, close_others: true)
