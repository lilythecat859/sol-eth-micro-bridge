// SPDX-License-Identifier: MIT
pragma solidity ^0.8.25;

contract FractalMint {
    mapping(bytes32 => bool) public minted;
    mapping(address => uint256) public lastMint;
    uint256 public constant FEE_BPS = 10; // 0.1 %
    uint256 public constant MIN_MINT_INTERVAL = 60; // 1 minute

    function verifyAndMint(bytes32 commitment, uint256 amount) external {
        require(block.timestamp - lastMint[msg.sender] > MIN_MINT_INTERVAL, "rate limited");
        require(!minted[commitment], "already minted");
        require(amount >= 10_000_000 && amount <= 100_000_000, "amount out of range (10-100 USDC)");
        minted[commitment] = true;
        lastMint[msg.sender] = block.timestamp;

        uint256 fee = amount * FEE_BPS / 10_000;
        uint256 mintAmount = amount - fee;
        payable(msg.sender).transfer(mintAmount);
    }

    receive() external payable {}
}